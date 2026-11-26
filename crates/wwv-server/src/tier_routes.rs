use crate::cross_service::{unauthorized, verify_cross_service_request};
use crate::state::AppState;
use axum::body::Bytes;
use axum::extract::{OriginalUri, Query, State};
use axum::http::{HeaderMap, Method, StatusCode};
use axum::response::Json;
use axum::routing::{get, post};
use axum::Router;
use chrono::{DateTime, Utc};
use serde_json::{json, Value};
use std::collections::HashMap;
use wwv_persistence::{
    active_org_for_session_token, count_org_instances, due_tier_lock_organizations,
    evaluate_org_tier, get_org_tier, resolve_org_id_by_email, IncomingTierState,
};

fn error(status: StatusCode, message: &str) -> (StatusCode, Json<Value>) {
    (status, Json(json!({"error":message})))
}

fn db(state: &AppState) -> Result<&wwv_persistence::Database, (StatusCode, Json<Value>)> {
    state
        .database
        .as_ref()
        .ok_or_else(|| error(StatusCode::SERVICE_UNAVAILABLE, "Database unavailable"))
}

fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(axum::http::header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .filter_map(|part| part.trim().split_once('='))
        .find(|(key, _)| *key == name)
        .map(|(_, value)| value.to_owned())
}

async fn session_org(state: &AppState, headers: &HeaderMap) -> Option<String> {
    let token = cookie_value(headers, "better-auth.session_token")?;
    active_org_for_session_token(state.database.as_ref()?.pool(), &token)
        .await
        .ok()
        .flatten()
}

async fn service_tier(
    State(state): State<AppState>,
    method: Method,
    OriginalUri(uri): OriginalUri,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let service_auth = verify_cross_service_request(&state, &method, uri.path(), &headers, &[])
        .await
        .is_ok();
    let pool = db(&state)?.pool();
    let organization_id = if service_auth {
        if let Some(id) = query.get("organizationId").filter(|v| !v.is_empty()) {
            id.clone()
        } else if let Some(email) = query.get("email").filter(|v| !v.is_empty()) {
            resolve_org_id_by_email(pool, email)
                .await
                .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?
                .ok_or_else(|| error(StatusCode::NOT_FOUND, "Organization not found for email"))?
        } else if let Some(id) = session_org(&state, &headers).await {
            id
        } else {
            return Err(error(
                StatusCode::BAD_REQUEST,
                "Unable to determine organization",
            ));
        }
    } else {
        let Some(active) = session_org(&state, &headers).await else {
            return Err(error(StatusCode::UNAUTHORIZED, "Unauthorized"));
        };
        if query
            .get("organizationId")
            .is_some_and(|requested| *requested != active)
        {
            return Err(error(StatusCode::FORBIDDEN, "Forbidden"));
        }
        active
    };
    let tier = get_org_tier(pool, &organization_id)
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?;
    let expired_trial = tier.status == "trialing"
        && tier
            .trial_ends_at
            .is_some_and(|trial_end| trial_end < Utc::now());
    let instance_count = count_org_instances(pool, &organization_id)
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?;
    Ok(Json(json!({
        "tier":tier.tier,
        "status":tier.status,
        "trialEndsAt":tier.trial_ends_at,
        "effectiveTier":if expired_trial{"free"}else{tier.tier.as_str()},
        "effectiveStatus":if expired_trial{"expired"}else{tier.status.as_str()},
        "instanceCount":instance_count,
    })))
}

fn parse_datetime(
    value: Option<&Value>,
    field: &str,
) -> Result<Option<DateTime<Utc>>, (StatusCode, Json<Value>)> {
    value
        .filter(|v| !v.is_null())
        .and_then(Value::as_str)
        .map(|raw| {
            DateTime::parse_from_rfc3339(raw)
                .map(|date| date.with_timezone(&Utc))
                .map_err(|_| error(StatusCode::BAD_REQUEST, &format!("Invalid {field} date")))
        })
        .transpose()
}

async fn service_tier_sync(
    State(state): State<AppState>,
    method: Method,
    OriginalUri(uri): OriginalUri,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    verify_cross_service_request(&state, &method, uri.path(), &headers, &body)
        .await
        .map_err(|_| unauthorized())?;
    let body: Value = serde_json::from_slice(&body)
        .map_err(|_| error(StatusCode::BAD_REQUEST, "Invalid JSON body"))?;
    let email = body
        .get("email")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let tier = body.get("tier").and_then(Value::as_str).unwrap_or_default();
    if email.is_empty() || tier.is_empty() {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "Missing required fields: email, tier",
        ));
    }
    if !["free", "pro", "team", "enterprise"].contains(&tier) {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "Invalid tier: Must be one of: free, pro, team, enterprise",
        ));
    }
    let status = body
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("active");
    if !["active", "trialing", "past_due", "suspended", "canceled"].contains(&status) {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "Invalid status: Must be one of: active, trialing, past_due, suspended, canceled",
        ));
    }
    let trial_ends_at = parse_datetime(body.get("trialEndsAt"), "trialEndsAt")?;
    let period_ends_at = if body.get("periodEndsAt").is_some_and(Value::is_null) {
        Some(None)
    } else if body.get("periodEndsAt").is_some() {
        Some(parse_datetime(body.get("periodEndsAt"), "periodEndsAt")?)
    } else {
        None
    };
    let pool = db(&state)?.pool();
    let Some(org_id) = resolve_org_id_by_email(pool, email)
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?
    else {
        return Err(error(
            StatusCode::NOT_FOUND,
            "Organization not found for email",
        ));
    };
    evaluate_org_tier(
        pool,
        &org_id,
        IncomingTierState {
            tier: tier.to_owned(),
            status: status.to_owned(),
            period_ends_at,
        },
        trial_ends_at,
    )
    .await
    .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?;
    Ok(Json(json!({
        "success":true,
        "organizationId":org_id,
        "tier":tier,
        "status":status,
    })))
}

async fn service_tier_lock_sweep(
    State(state): State<AppState>,
    method: Method,
    OriginalUri(uri): OriginalUri,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    verify_cross_service_request(&state, &method, uri.path(), &headers, &body)
        .await
        .map_err(|_| unauthorized())?;
    let pool = db(&state)?.pool();
    let due = due_tier_lock_organizations(pool, 25)
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?;
    let mut locked = 0;
    let mut unapplied = 0;
    let mut failed = 0;
    for organization_id in &due {
        let stored = get_org_tier(pool, organization_id).await;
        let Ok(stored) = stored else {
            failed += 1;
            continue;
        };
        let result = evaluate_org_tier(
            pool,
            organization_id,
            IncomingTierState {
                tier: stored.tier,
                status: stored.status,
                period_ends_at: None,
            },
            stored.trial_ends_at,
        )
        .await;
        match result {
            Ok(evaluation) if !evaluation.applied => unapplied += 1,
            Ok(evaluation) if evaluation.affected > 0 => locked += 1,
            Ok(_) => {}
            Err(_) => failed += 1,
        }
    }
    Ok(Json(json!({
        "success":failed == 0,
        "due":due.len(),
        "locked":locked,
        "unapplied":unapplied,
        "failed":failed,
        "hasMore":due.len() == 25,
    })))
}

pub fn tier_router() -> Router<AppState> {
    Router::new()
        .route("/api/service/tier", get(service_tier))
        .route("/api/service/tier-sync", post(service_tier_sync))
        .route(
            "/api/service/tier-lock-sweep",
            post(service_tier_lock_sweep),
        )
}
