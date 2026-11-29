use crate::auth_routes::configured_admin_password;
use crate::resolve_server_edition;
use crate::state::AppState;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::Json;
use axum::routing::post;
use axum::Router;
use serde_json::{json, Value};
use wwv_persistence::{
    activate_provisioned_user, consume_setup_token, organization_name_by_id, validate_setup_token,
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
            "Invalid or expired setup link.",
        ));
    };
    let (email, name) =
        sqlx::query_as::<_, (String, String)>(r#"SELECT email,name FROM "user" WHERE id=$1"#)
            .bind(&record.user_id)
            .fetch_optional(pool)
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
        "name":name,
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
    let name = body
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let email = body
        .get("email")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let Some(password) = body
        .get("password")
        .and_then(Value::as_str)
        .filter(|v| !v.is_empty())
    else {
        return Err(error(StatusCode::BAD_REQUEST, "All fields are required."));
    };
    if name.is_empty() || email.is_empty() {
        return Err(error(StatusCode::BAD_REQUEST, "All fields are required."));
    }
    let (score, feedback) = wwv_persistence::evaluate_password_strength(password);
    if score < 2 {
        return Err(error(StatusCode::BAD_REQUEST, &feedback));
    }
    if password.len() < 8 {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "Password must be at least 8 characters.",
        ));
    }
    let pool = db(&state)?.pool();
    let Some(record) = consume_setup_token(pool, token)
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Internal server error"))?
    else {
        return Err(error(
            StatusCode::UNAUTHORIZED,
            "Invalid or expired setup link.",
        ));
    };
    let normalized_email = email.trim().to_ascii_lowercase();
    let password_hash = wwv_persistence::hash_password(password)
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "Failed to hash password"))?;
    activate_provisioned_user(
        pool,
        &record.user_id,
        name,
        &normalized_email,
        &password_hash,
    )
    .await
    .map_err(|_| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "An unexpected error occurred. Please try again.",
        )
    })?;
    Ok(Json(json!({"success":true})))
}

async fn create_admin(
    State(state): State<AppState>,
    Json(body): Json<Value>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let name = body
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let email = body
        .get("email")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let password = body.get("password").and_then(Value::as_str).unwrap_or("");
    let confirm = body.get("confirm").and_then(Value::as_str).unwrap_or("");
    if name.is_empty() || email.is_empty() || password.is_empty() {
        return Err(error(StatusCode::BAD_REQUEST, "All fields are required."));
    }
    let (score, feedback) = wwv_persistence::evaluate_password_strength(password);
    if score < 2 {
        return Err(error(StatusCode::BAD_REQUEST, &feedback));
    }
    if password.len() < 8 {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "Password must be at least 8 characters.",
        ));
    }
    if password != confirm {
        return Err(error(StatusCode::BAD_REQUEST, "Passwords do not match."));
    }
    let pool = db(&state)?.pool();
    let role = if resolve_server_edition() == wwv_core::Edition::Demo {
        "demo-admin"
    } else {
        "admin"
    };
    let created = wwv_persistence::create_initial_admin_user(pool, name, email, password, role)
        .await
        .map_err(|err| {
            tracing::error!(error = %err, "initial admin user creation failed");
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to create admin account",
            )
        })?;
    if !created {
        return Err(error(
            StatusCode::BAD_REQUEST,
            "Admin account already exists.",
        ));
    }
    Ok(Json(json!({"success":true})))
}

async fn ensure_admin(
    State(state): State<AppState>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let pool = db(&state)?.pool();
    let Some(password) = configured_admin_password() else {
        return Ok(Json(json!({"seeded":false,"skipped":true})));
    };
    let email = std::env::var("WWV_ADMIN_EMAIL")
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "admin@worldwideview.local".into());
    let role = if resolve_server_edition() == wwv_core::Edition::Demo {
        "demo-admin"
    } else {
        "admin"
    };
    match wwv_persistence::seed_initial_admin(pool, &email, &password, role).await {
        Ok(true) => Ok(Json(json!({"seeded":true,"email":email}))),
        Ok(false) => Ok(Json(json!({"seeded":false,"skipped":true}))),
        Err(err) => {
            tracing::error!(error = %err, "initial admin seed failed");
            Ok(Json(json!({"seeded":false,"error":"Admin seeding failed"})))
        }
    }
}

pub fn setup_router() -> Router<AppState> {
    Router::new()
        .route("/api/setup/validate", post(validate))
        .route("/api/setup/activate", post(activate))
        .route("/api/setup/create-admin", post(create_admin))
        .route("/api/setup/ensure-admin", post(ensure_admin))
}
