use crate::state::AppState;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::Json;
use axum::routing::post;
use axum::Router;
use serde_json::{json, Value};
use wwv_persistence::{
    activate_credential_account, consume_setup_token, organization_name_by_id, user_email_by_id,
    validate_setup_token,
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

async fn validate(
    State(state): State<AppState>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let Some(token) = body
        .get("token")
        .and_then(Value::as_str)
        .filter(|v| !v.is_empty())
    else {
        return Err(error(StatusCode::BAD_REQUEST, "token is required"));
    };
    let pool = db(&state)?.pool();
    let Some(record) = validate_setup_token(pool, token)
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?
    else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "Invalid or expired setup token",
        ));
    };
    let email = user_email_by_id(pool, &record.user_id)
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?
        .ok_or_else(|| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to validate setup token",
            )
        })?;
    let organization_name = if let Some(organization_id) = record.organization_id.as_deref() {
        organization_name_by_id(pool, organization_id)
            .await
            .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?
    } else {
        None
    };
    Ok(Json(json!({
        "valid":true,
        "email":email,
        "organizationName":organization_name,
    })))
}

async fn activate(
    State(state): State<AppState>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let Some(token) = body
        .get("token")
        .and_then(Value::as_str)
        .filter(|v| !v.is_empty())
    else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "token and password are required",
        ));
    };
    let Some(password) = body
        .get("password")
        .and_then(Value::as_str)
        .filter(|v| !v.is_empty())
    else {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "token and password are required",
        ));
    };
    if !(8..=128).contains(&password.len()) {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "Password must be between 8 and 128 characters",
        ));
    }
    let (score, feedback) = wwv_persistence::evaluate_password_strength(password);
    if score < 2 {
        return Err(error(StatusCode::BAD_REQUEST, &feedback));
    }
    let pool = db(&state)?.pool();
    let Some(record) = consume_setup_token(pool, token)
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?
    else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "Invalid or expired setup token",
        ));
    };
    let Some(email) = user_email_by_id(pool, &record.user_id)
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?
    else {
        return Err(error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Internal server error",
        ));
    };
    let password_hash = wwv_persistence::hash_password(password)
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Failed to hash password"))?;
    activate_credential_account(pool, &record.user_id, &email, &password_hash)
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?;
    Ok(Json(json!({"success":true})))
}

pub fn setup_router() -> Router<AppState> {
    Router::new()
        .route("/api/setup/validate", post(validate))
        .route("/api/setup/activate", post(activate))
}
