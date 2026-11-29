use crate::auth_routes::authenticate_session;
use crate::rate_limit::{api_key_management_limiter, enforce_rate_limit};
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::Json;
use axum::routing::{delete, get};
use axum::Router;
use serde::Deserialize;
use serde_json::{json, Value};
use wwv_persistence::{
    count_user_api_keys, delete_favorite, delete_user_api_key, insert_user_api_key, list_favorites,
    list_user_api_keys, upsert_favorite,
};

fn error(status: StatusCode, message: &str) -> (StatusCode, Json<Value>) {
    (status, Json(json!({ "error": message })))
}

fn db(state: &AppState) -> Result<&wwv_persistence::Database, (StatusCode, Json<Value>)> {
    state
        .database
        .as_ref()
        .ok_or_else(|| error(StatusCode::SERVICE_UNAVAILABLE, "Database unavailable"))
}

async fn require_user(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<String, (StatusCode, Json<Value>)> {
    authenticate_session(state, headers)
        .await
        .ok_or_else(|| error(StatusCode::UNAUTHORIZED, "Unauthorized"))
}

async fn list_keys(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if state.demo_mode {
        return Err(error(
            StatusCode::FORBIDDEN,
            "Not available in demo edition",
        ));
    }
    let user_id = require_user(&state, &headers).await?;
    let keys = list_user_api_keys(db(&state)?.pool(), &user_id)
        .await
        .map_err(|_| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to fetch API keys",
            )
        })?;
    Ok(Json(json!({ "keys": keys })))
}

#[derive(Deserialize)]
struct CreateKeyBody {
    name: Option<String>,
}

async fn create_key(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<CreateKeyBody>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    if state.demo_mode {
        return Err(error(
            StatusCode::FORBIDDEN,
            "Not available in demo edition",
        ));
    }
    let user_id = require_user(&state, &headers).await?;
    let raw_name = body.name.unwrap_or_default().trim().to_owned();
    if raw_name.len() > 64 {
        return Ok((
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({"error":"name_too_long","message":"Name must be 64 characters or fewer"})),
        ));
    }
    let pool = db(&state)?.pool();
    let count = count_user_api_keys(pool, &user_id).await.map_err(|_| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to create API key",
        )
    })?;
    if count >= 3 {
        return Ok((
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(
                json!({"error":"max_keys_reached","message":"Maximum of 3 API keys allowed per user"}),
            ),
        ));
    }
    let name = if raw_name.is_empty() {
        format!("API Key {}", count + 1)
    } else {
        raw_name
    };
    let signer = state.api_key_signer.as_ref().ok_or_else(|| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to create API key",
        )
    })?;
    let generated = signer.generate_api_key();
    let id = insert_user_api_key(pool, &user_id, None, &name, &generated)
        .await
        .map_err(|_| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to create API key",
            )
        })?;
    Ok((
        StatusCode::CREATED,
        Json(
            json!({"key": {"id": id, "name": name, "createdAt": wwv_core::format_js_timestamp(&chrono::Utc::now()), "fullToken": generated.full_token}}),
        ),
    ))
}

async fn remove_key(
    State(state): State<AppState>,
    Path(id): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if state.demo_mode {
        return Err(error(
            StatusCode::FORBIDDEN,
            "Not available in demo edition",
        ));
    }
    let user_id = require_user(&state, &headers).await?;
    let rows = delete_user_api_key(db(&state)?.pool(), &user_id, &id)
        .await
        .map_err(|_| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to delete API key",
            )
        })?;
    if rows == 0 {
        return Err(error(StatusCode::NOT_FOUND, "API key not found"));
    }
    Ok(Json(json!({"success": true})))
}

async fn get_favorites(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let user_id = require_user(&state, &headers).await?;
    let favorites = list_favorites(db(&state)?.pool(), &user_id, None)
        .await
        .map_err(|_| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to fetch favorites",
            )
        })?;
    Ok(Json(json!(favorites)))
}

#[derive(Deserialize)]
struct FavoriteBody {
    #[serde(rename = "entityId")]
    entity_id: Option<String>,
    #[serde(rename = "pluginId")]
    plugin_id: Option<String>,
    label: Option<String>,
    #[serde(rename = "pluginName")]
    plugin_name: Option<String>,
}

async fn post_favorite(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<FavoriteBody>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let user_id = require_user(&state, &headers).await?;
    let (Some(entity_id), Some(plugin_id), Some(label), Some(plugin_name)) =
        (body.entity_id, body.plugin_id, body.label, body.plugin_name)
    else {
        return Err(error(StatusCode::BAD_REQUEST, "Missing required fields"));
    };
    let favorite = upsert_favorite(
        db(&state)?.pool(),
        &user_id,
        None,
        &entity_id,
        &plugin_id,
        &label,
        &plugin_name,
        None,
    )
    .await
    .map_err(|_| {
        error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to create favorite",
        )
    })?;
    Ok(Json(json!(favorite)))
}

#[derive(Deserialize)]
struct FavoriteDeleteQuery {
    #[serde(rename = "entityId")]
    entity_id: Option<String>,
}

async fn delete_user_favorite(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<FavoriteDeleteQuery>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let user_id = require_user(&state, &headers).await?;
    let Some(entity_id) = query.entity_id else {
        return Err(error(StatusCode::BAD_REQUEST, "Missing entityId"));
    };
    delete_favorite(db(&state)?.pool(), &user_id, &entity_id)
        .await
        .map_err(|_| {
            error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to delete favorite",
            )
        })?;
    Ok(Json(json!({"success": true})))
}

pub fn user_router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/api-keys",
            get(list_keys)
                .post(create_key)
                .route_layer(axum::middleware::from_fn_with_state(
                    api_key_management_limiter(),
                    enforce_rate_limit,
                )),
        )
        .route(
            "/api/api-keys/{id}",
            delete(remove_key).route_layer(axum::middleware::from_fn_with_state(
                api_key_management_limiter(),
                enforce_rate_limit,
            )),
        )
        .route(
            "/api/user/favorites",
            get(get_favorites)
                .post(post_favorite)
                .delete(delete_user_favorite),
        )
}
