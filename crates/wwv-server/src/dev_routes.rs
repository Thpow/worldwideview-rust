use crate::state::AppState;
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{Json, Response};
use axum::routing::post;
use axum::Router;
use serde_json::{json, Value};
use wwv_core::{parse_wwv_manifest_value, validate_manifest_value};

fn cors(mut response: Response) -> Response {
    response.headers_mut().insert(
        header::ACCESS_CONTROL_ALLOW_ORIGIN,
        HeaderValue::from_static("*"),
    );
    response
}

async fn preflight() -> Response {
    let mut response = Response::new(axum::body::Body::empty());
    *response.status_mut() = StatusCode::NO_CONTENT;
    let headers = response.headers_mut();
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_ORIGIN,
        HeaderValue::from_static("*"),
    );
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_METHODS,
        HeaderValue::from_static("POST, OPTIONS"),
    );
    headers.insert(
        header::ACCESS_CONTROL_ALLOW_HEADERS,
        HeaderValue::from_static("Content-Type"),
    );
    response
}

async fn load_unpacked(Json(body): Json<Value>) -> Response {
    if std::env::var("NODE_ENV").as_deref() != Ok("development")
        && std::env::var("WWV_PLUGIN_DEV").as_deref() != Ok("true")
    {
        return cors(
            (
                StatusCode::FORBIDDEN,
                Json(
                    json!({"error":"Developer mode is only available in development environments"}),
                ),
            )
                .into_response(),
        );
    }
    let parsed = match parse_wwv_manifest_value(&body) {
        Ok(v) => v,
        Err(_) => {
            return cors(
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({"error":"Failed to parse or load unpacked manifest"})),
                )
                    .into_response(),
            )
        }
    };
    let validation = validate_manifest_value(&parsed);
    if !validation.valid {
        return cors(
            (
                StatusCode::BAD_REQUEST,
                Json(json!({"error":"Invalid manifest","details":validation.errors})),
            )
                .into_response(),
        );
    }
    cors(
        (
            StatusCode::OK,
            Json(json!({"status":"loaded","manifest":parsed})),
        )
            .into_response(),
    )
}

use axum::response::IntoResponse;
pub fn dev_router() -> Router<AppState> {
    Router::new().route(
        "/api/dev/load-unpacked",
        post(load_unpacked).options(preflight),
    )
}
