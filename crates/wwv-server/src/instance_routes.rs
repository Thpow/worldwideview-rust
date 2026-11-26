use crate::cross_service::{unauthorized, verify_cross_service_request};
use crate::state::AppState;
use axum::body::Bytes;
use axum::extract::{OriginalUri, Path, Query, State};
use axum::http::{HeaderMap, Method, StatusCode};
use axum::response::Json;
use axum::routing::{delete, get, post};
use axum::Router;
use serde_json::{json, Value};
use std::collections::HashMap;
use uuid::Uuid;
use wwv_persistence::{
    create_cloud_user, create_setup_token, create_workspace, delete_workspace,
    update_workspace_tier, user_exists, user_id_by_email, workspace_by_id, workspace_by_subdomain,
    workspace_memberships_for_user, workspace_setup_completed,
};

fn error(status: StatusCode, message: &str) -> (StatusCode, Json<Value>) {
    (status, Json(json!({"error":message})))
}

fn normalize_host(value: Option<&str>) -> String {
    value
        .and_then(|value| value.split(',').next())
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase()
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches('.')
        .trim_end_matches('/')
        .to_owned()
}

fn normalize_base_url(value: Option<String>) -> String {
    let trimmed = value
        .unwrap_or_default()
        .trim()
        .trim_end_matches('/')
        .to_owned();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed
    } else {
        format!("https://{trimmed}")
    }
}

fn is_loopback_host(host: &str) -> bool {
    let host = host.split(':').next().unwrap_or(host);
    host.eq_ignore_ascii_case("localhost")
        || host == "127.0.0.1"
        || host == "::1"
        || host == "[::1]"
}

fn scheme_for(host: &str) -> &'static str {
    if is_loopback_host(host) {
        "http"
    } else {
        "https"
    }
}

fn resolve_instance_base_url(headers: &HeaderMap, subdomain: Option<&str>) -> String {
    let tenant_domain = normalize_host(
        std::env::var("NEXT_PUBLIC_WWV_TENANT_DOMAIN")
            .ok()
            .as_deref(),
    );
    if let Some(subdomain) = subdomain.map(str::trim).filter(|value| !value.is_empty()) {
        if !tenant_domain.is_empty() {
            return format!(
                "{}://{}.{}",
                scheme_for(&tenant_domain),
                subdomain.to_ascii_lowercase(),
                tenant_domain
            );
        }
    }
    let configured = normalize_base_url(std::env::var("NEXT_PUBLIC_APP_URL").ok());
    if !configured.is_empty() {
        return configured;
    }
    let forwarded_host = normalize_host(
        headers
            .get("x-forwarded-host")
            .and_then(|value| value.to_str().ok()),
    );
    if !forwarded_host.is_empty() {
        let reported = headers
            .get("x-forwarded-proto")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split(',').next())
            .map(str::trim)
            .unwrap_or_default()
            .to_ascii_lowercase();
        let proto = if reported == "http" || reported == "https" {
            reported
        } else {
            scheme_for(&forwarded_host).to_owned()
        };
        return format!("{proto}://{forwarded_host}");
    }
    let request_host = normalize_host(headers.get("host").and_then(|value| value.to_str().ok()));
    if !request_host.is_empty() {
        return format!("{}://{}", scheme_for(&request_host), request_host);
    }
    String::new()
}

fn db(state: &AppState) -> Result<&wwv_persistence::Database, (StatusCode, Json<Value>)> {
    state
        .database
        .as_ref()
        .ok_or_else(|| error(StatusCode::SERVICE_UNAVAILABLE, "Database unavailable"))
}

async fn verify_get(
    state: &AppState,
    method: &Method,
    uri: &axum::http::Uri,
    headers: &HeaderMap,
) -> Result<(), (StatusCode, Json<Value>)> {
    verify_cross_service_request(state, method, uri.path(), headers, &[])
        .await
        .map_err(|_| unauthorized())
}

async fn list_instances(
    State(state): State<AppState>,
    method: Method,
    OriginalUri(uri): OriginalUri,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    verify_get(&state, &method, &uri, &headers).await?;
    let Some(user_id) = query.get("userId").filter(|v| !v.is_empty()) else {
        return Err(error(StatusCode::BAD_REQUEST, "userId is required"));
    };
    let pool = db(&state)?.pool();
    let mut lookup_user = user_id.clone();
    let mut memberships = workspace_memberships_for_user(pool, &lookup_user)
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?;
    if memberships.is_empty() {
        if let Some(email) = query.get("email") {
            if let Ok(Some(found)) = user_id_by_email(pool, email).await {
                lookup_user = found;
                memberships = workspace_memberships_for_user(pool, &lookup_user)
                    .await
                    .map_err(|_| {
                        error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error")
                    })?;
            }
        }
    }
    let instances = memberships
        .into_iter()
        .map(|(membership, workspace)| {
            json!({
                "id":workspace.id,
                "name":workspace.name,
                "subdomain":workspace.subdomain,
                "status":workspace.status,
                "plan":workspace.plan,
                "createdAt":workspace.created_at,
                "role":membership.role,
            })
        })
        .collect::<Vec<_>>();
    Ok(Json(json!({"instances":instances})))
}

fn valid_subdomain(subdomain: &str) -> bool {
    let bytes = subdomain.as_bytes();
    (3..=63).contains(&bytes.len())
        && bytes[0].is_ascii_alphanumeric()
        && bytes[bytes.len() - 1].is_ascii_alphanumeric()
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
}

async fn create_instance(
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
    let Some(raw_subdomain) = body.get("subdomain").and_then(Value::as_str) else {
        return Err(error(StatusCode::BAD_REQUEST, "subdomain is required"));
    };
    let Some(user_id) = body.get("userId").and_then(Value::as_str) else {
        return Err(error(StatusCode::BAD_REQUEST, "userId is required"));
    };
    let subdomain = raw_subdomain.trim().to_ascii_lowercase();
    if !valid_subdomain(&subdomain) {
        return Err(error(StatusCode::BAD_REQUEST, "Invalid subdomain format"));
    }
    let pool = db(&state)?.pool();
    if workspace_by_subdomain(pool, &subdomain)
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?
        .is_some()
    {
        return Err(error(StatusCode::CONFLICT, "Subdomain already taken"));
    }
    let mut setup_token = None;
    if !user_exists(pool, user_id)
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?
    {
        let Some(email) = body.get("email").and_then(Value::as_str) else {
            return Err(error(
                StatusCode::BAD_REQUEST,
                "User not found and could not be created",
            ));
        };
        let normalized = email.trim().to_ascii_lowercase();
        let existing = user_id_by_email(pool, &normalized)
            .await
            .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?;
        let effective_user = existing.unwrap_or_else(|| user_id.to_owned());
        if effective_user == user_id && !user_exists(pool, &effective_user).await.unwrap_or(false) {
            let placeholder = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
            let password_hash = wwv_persistence::hash_password(&placeholder)
                .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?;
            create_cloud_user(pool, user_id, &normalized, &password_hash)
                .await
                .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?;
            setup_token = create_setup_token(pool, user_id, None).await.ok();
        }
    }
    let owner_id = if let Some(email) = body.get("email").and_then(Value::as_str) {
        user_id_by_email(pool, &email.trim().to_ascii_lowercase())
            .await
            .ok()
            .flatten()
            .unwrap_or_else(|| user_id.to_owned())
    } else {
        user_id.to_owned()
    };
    let workspace = create_workspace(
        pool,
        body.get("name")
            .and_then(Value::as_str)
            .unwrap_or(&subdomain),
        &subdomain,
        &owner_id,
        body.get("tier").and_then(Value::as_str).unwrap_or("free"),
    )
    .await
    .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?;
    let mut response = json!({
        "id":workspace.id,
        "name":workspace.name,
        "subdomain":workspace.subdomain,
        "status":workspace.status,
        "plan":workspace.plan,
        "tier":workspace.tier,
        "createdAt":workspace.created_at,
    });
    if let Some(token) = setup_token {
        response["setupToken"] = json!(token);
        response["setupUrl"] = json!(format!("/setup?token={token}"));
    }
    Ok(Json(response))
}

async fn delete_instance(
    State(state): State<AppState>,
    method: Method,
    OriginalUri(uri): OriginalUri,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    verify_get(&state, &method, &uri, &headers).await?;
    let rows = delete_workspace(db(&state)?.pool(), &id)
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?;
    if rows == 0 {
        return Err(error(StatusCode::NOT_FOUND, "Workspace not found"));
    }
    Ok(Json(json!({"success":true,"id":id})))
}

async fn instance_status(
    State(state): State<AppState>,
    method: Method,
    OriginalUri(uri): OriginalUri,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    verify_get(&state, &method, &uri, &headers).await?;
    let pool = db(&state)?.pool();
    let Some(workspace) = workspace_by_id(pool, &id)
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?
    else {
        return Err(error(StatusCode::NOT_FOUND, "Workspace not found"));
    };
    let completed = workspace_setup_completed(pool, &id)
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?;
    Ok(Json(
        json!({"id":workspace.id,"subdomain":workspace.subdomain,"setupCompleted":completed}),
    ))
}

async fn instance_tier(
    State(state): State<AppState>,
    method: Method,
    OriginalUri(uri): OriginalUri,
    headers: HeaderMap,
    Path(id): Path<String>,
    body: Bytes,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    verify_cross_service_request(&state, &method, uri.path(), &headers, &body)
        .await
        .map_err(|_| unauthorized())?;
    let body: Value = serde_json::from_slice(&body)
        .map_err(|_| error(StatusCode::BAD_REQUEST, "Invalid JSON body"))?;
    let tier = body.get("tier").and_then(Value::as_str).unwrap_or_default();
    if !["free", "pro", "team", "enterprise"].contains(&tier) {
        return Err(error(StatusCode::BAD_REQUEST, "Invalid tier"));
    }
    let pool = db(&state)?.pool();
    if workspace_by_id(pool, &id).await.ok().flatten().is_none() {
        return Err(error(StatusCode::NOT_FOUND, "Workspace not found"));
    }
    let Some(updated) = update_workspace_tier(pool, &id, tier, true)
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?
    else {
        return Err(error(StatusCode::NOT_FOUND, "Workspace not found"));
    };
    Ok(Json(
        json!({"id":updated.id,"tier":updated.tier,"locked":updated.locked,"lockedReason":updated.locked_reason}),
    ))
}

async fn internal_workspace(
    State(state): State<AppState>,
    Path(subdomain): Path<String>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let edition = std::env::var("WWV_EDITION").unwrap_or_else(|_| "local".into());
    if edition != "cloud" {
        return Ok(Json(
            json!({"status":"active","plan":"basic","tier":"free","locked":false,"lockedReason":null}),
        ));
    }
    let Some(workspace) = workspace_by_subdomain(db(&state)?.pool(), &subdomain)
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?
    else {
        return Err(error(StatusCode::NOT_FOUND, "Workspace not found"));
    };
    Ok(Json(json!({
        "status":workspace.status,
        "plan":workspace.plan,
        "tier":workspace.tier,
        "locked":workspace.locked,
        "lockedReason":workspace.locked_reason,
    })))
}

async fn provision_account_route(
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
    let name = body.get("name").and_then(Value::as_str).unwrap_or_default();
    let hub_user_id = body
        .get("hubUserId")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if email.is_empty() || name.is_empty() || hub_user_id.is_empty() {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "Missing required fields: email, name, hubUserId",
        ));
    }
    let Some(account) = wwv_persistence::provision_account(
        db(&state)?.pool(),
        &email.trim().to_ascii_lowercase(),
        name,
    )
    .await
    .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?
    else {
        return Err((
            StatusCode::CONFLICT,
            Json(
                json!({"error":"Provisioning could not be completed, retry","code":"PROVISION_INCOMPLETE"}),
            ),
        ));
    };
    let base_url = resolve_instance_base_url(&headers, None);
    Ok(Json(json!({
        "setupToken":account.raw_token,
        "setupUrl":format!("{}/setup?token={}",base_url,account.raw_token),
    })))
}

pub fn instance_router() -> Router<AppState> {
    Router::new()
        .route("/api/instance", get(list_instances).post(create_instance))
        .route("/api/provision", post(provision_account_route))
        .route("/api/instance/{id}", delete(delete_instance))
        .route("/api/instance/{id}/status", get(instance_status))
        .route("/api/instance/{id}/tier", post(instance_tier))
        .route(
            "/api/internal/workspace/{subdomain}",
            get(internal_workspace),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forwarded_host_controls_setup_base_url() {
        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-host", "tenant.example.com".parse().unwrap());
        headers.insert("x-forwarded-proto", "https".parse().unwrap());
        assert_eq!(
            resolve_instance_base_url(&headers, None),
            "https://tenant.example.com"
        );
    }

    #[test]
    fn loopback_host_uses_http() {
        let mut headers = HeaderMap::new();
        headers.insert("host", "127.0.0.1:18099".parse().unwrap());
        assert_eq!(
            resolve_instance_base_url(&headers, None),
            "http://127.0.0.1:18099"
        );
    }
}
