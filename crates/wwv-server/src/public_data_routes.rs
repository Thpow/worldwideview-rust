use crate::rate_limit::{enforce_rate_limit, osm_search_limiter};
use crate::resolve_server_edition;
use crate::state::AppState;
use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{Json, Response};
use axum::routing::get;
use axum::Router;
use serde::Deserialize;
use serde_json::{json, Value};

const WEATHER_LAYERS: [(&str, &str, &str); 5] = [
    ("clouds_new", "Clouds", "Cloud coverage"),
    ("precipitation_new", "Precipitation", "Rain and snow"),
    ("pressure_new", "Sea Level Pressure", "Atmospheric pressure"),
    ("wind_new", "Wind Speed", "Wind speed and direction"),
    ("temp_new", "Temperature", "Surface temperature"),
];

async fn weather_layers() -> Json<Value> {
    let configured = std::env::var("OPENWEATHERMAP_API_KEY").is_ok();
    let layers = WEATHER_LAYERS
        .iter()
        .map(|(id, name, description)| json!({"id":id,"name":name,"description":description}))
        .collect::<Vec<_>>();
    Json(
        json!({"configured":configured,"tileUrlTemplate":configured.then_some("/api/weather/tile/{z}/{x}/{y}?layer={layer}"),"layers":layers}),
    )
}

#[derive(Deserialize)]
struct WeatherTileQuery {
    layer: Option<String>,
}

fn json_error(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({"error":message}))).into_response()
}

async fn weather_tile(
    State(state): State<AppState>,
    Path((z, x, y)): Path<(String, String, String)>,
    Query(query): Query<WeatherTileQuery>,
) -> Response {
    let Some(layer) = query
        .layer
        .filter(|l| WEATHER_LAYERS.iter().any(|(id, _, _)| id == l))
    else {
        return json_error(
            StatusCode::BAD_REQUEST,
            &format!(
                "Invalid layer. Must be one of: {}",
                WEATHER_LAYERS
                    .iter()
                    .map(|v| v.0)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        );
    };
    let Ok(zn) = z.parse::<u32>() else {
        return json_error(StatusCode::BAD_REQUEST, "Invalid tile coordinates");
    };
    if zn > 18 {
        return json_error(StatusCode::BAD_REQUEST, "Invalid tile coordinates");
    }
    let max = 2u64.pow(zn);
    let (Ok(xn), Ok(yn)) = (x.parse::<u64>(), y.parse::<u64>()) else {
        return json_error(StatusCode::BAD_REQUEST, "Invalid tile coordinates");
    };
    if xn >= max || yn >= max {
        return json_error(StatusCode::BAD_REQUEST, "Invalid tile coordinates");
    }
    let Ok(api_key) = std::env::var("OPENWEATHERMAP_API_KEY") else {
        return json_error(
            StatusCode::SERVICE_UNAVAILABLE,
            "Weather API not configured",
        );
    };
    let url =
        format!("https://tile.openweathermap.org/map/{layer}/{z}/{x}/{y}.png?appid={api_key}");
    let Ok(response) = state
        .http_client
        .get(url)
        .header("User-Agent", "WorldWideView/1.0")
        .send()
        .await
    else {
        return json_error(StatusCode::BAD_GATEWAY, "Failed to fetch weather tile");
    };
    if !response.status().is_success() {
        return json_error(StatusCode::BAD_GATEWAY, "Failed to fetch weather tile");
    }
    let Ok(bytes) = response.bytes().await else {
        return json_error(StatusCode::BAD_GATEWAY, "Failed to fetch weather tile");
    };
    Response::builder()
        .status(200)
        .header(header::CONTENT_TYPE, "image/png")
        .header(
            header::CACHE_CONTROL,
            "public, max-age=600, stale-while-revalidate=300",
        )
        .body(Body::from(bytes))
        .unwrap()
}

#[derive(Deserialize)]
struct PlacesSearchQuery {
    input: Option<String>,
}

fn google_key(headers: &HeaderMap) -> Option<String> {
    headers
        .get("x-user-google-key")
        .and_then(|v| v.to_str().ok())
        .filter(|v| v.len() >= 20)
        .map(str::to_owned)
        .or_else(|| std::env::var("GOOGLE_MAPS_API_KEY").ok())
        .or_else(|| std::env::var("NEXT_PUBLIC_GOOGLE_MAPS_API_KEY").ok())
}

async fn places_search(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<PlacesSearchQuery>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let Some(input) = query.input.filter(|v| !v.is_empty()) else {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"Input is required"})),
        ));
    };
    let Some(api_key) = google_key(&headers) else {
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error":"Server configuration error"})),
        ));
    };
    let url = format!(
        "https://maps.googleapis.com/maps/api/place/autocomplete/json?input={}&key={api_key}",
        urlencoding::encode(&input)
    );
    let data = state
        .http_client
        .get(url)
        .send()
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error":"Internal server error"})),
            )
        })?
        .json::<Value>()
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error":"Internal server error"})),
            )
        })?;
    let status = data
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if status != "OK" && status != "ZERO_RESULTS" {
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error":"Failed to fetch predictions"})),
        ));
    }
    let predictions=data.get("predictions").and_then(Value::as_array).cloned().unwrap_or_default().iter().map(|p|json!({
        "description":p.get("description").and_then(Value::as_str).unwrap_or(""),
        "placeId":p.get("place_id"),
        "mainText":p.pointer("/structured_formatting/main_text").or_else(||p.get("description")),
        "secondaryText":p.pointer("/structured_formatting/secondary_text").cloned().unwrap_or_else(||"".into()),
        "types":p.get("types"),
    })).collect::<Vec<_>>();
    Ok(Json(json!({"predictions":predictions})))
}

#[derive(Deserialize)]
struct PlacesDetailsQuery {
    place_id: Option<String>,
}

async fn places_details(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<PlacesDetailsQuery>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let Some(place_id) = query.place_id.filter(|v| !v.is_empty()) else {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"place_id is required"})),
        ));
    };
    let Some(api_key) = google_key(&headers) else {
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error":"Server configuration error"})),
        ));
    };
    let url=format!("https://maps.googleapis.com/maps/api/place/details/json?place_id={}&fields=geometry,name,types,formatted_address&key={api_key}",urlencoding::encode(&place_id));
    let data = state
        .http_client
        .get(url)
        .send()
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error":"Internal server error"})),
            )
        })?
        .json::<Value>()
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({"error":"Internal server error"})),
            )
        })?;
    if data.get("status").and_then(Value::as_str) != Some("OK") {
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({"error":"Failed to fetch place details"})),
        ));
    }
    let Some(location) = data.pointer("/result/geometry/location") else {
        return Err((
            StatusCode::NOT_FOUND,
            Json(json!({"error":"No geometry found for place"})),
        ));
    };
    Ok(Json(json!({
        "lat":location.get("lat"),"lon":location.get("lng"),
        "name":data.pointer("/result/name").cloned().unwrap_or_else(||"".into()),
        "types":data.pointer("/result/types").cloned().unwrap_or_else(||json!([])),
        "viewport":data.pointer("/result/geometry/viewport").cloned().unwrap_or(Value::Null),
    })))
}

use axum::response::IntoResponse;
pub fn public_data_router() -> Router<AppState> {
    Router::new()
        .route("/api/weather/layers", get(weather_layers))
        .route("/api/weather/tile/{z}/{x}/{y}", get(weather_tile))
        .route("/api/places/search", get(places_search))
        .route("/api/places/details", get(places_details))
        .route("/api/build", get(build_info))
        .route(
            "/api/plugins/osm-search",
            axum::routing::post(osm_search).route_layer(axum::middleware::from_fn_with_state(
                osm_search_limiter(),
                enforce_rate_limit,
            )),
        )
}

async fn build_info(State(_state): State<AppState>) -> Json<Value> {
    Json(json!({
        "build_id": std::env::var("NEXT_PUBLIC_WWV_BUILD_ID").unwrap_or_else(|_| "dev".into()),
        "built_at": std::env::var("NEXT_PUBLIC_WWV_BUILD_AT").ok(),
        "public_flags": {
            "agent_bus_enabled": std::env::var("NEXT_PUBLIC_WWV_AGENT_BUS_ENABLED").as_deref()==Ok("true"),
            "edition": resolve_server_edition().as_str(),
        }
    }))
}

#[derive(Deserialize)]
struct OsmSearchBody {
    query: Option<Value>,
}

fn osm_query_allowed(query: &str) -> bool {
    query.bytes().all(|b| {
        b.is_ascii_alphanumeric() || b.is_ascii_whitespace() || b".,;()[]{}!=><~\"@/:-".contains(&b)
    })
}

async fn osm_search(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<OsmSearchBody>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    if crate::auth_routes::authenticate_session(&state, &headers)
        .await
        .is_none()
    {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({"error":"Unauthorized"})),
        ));
    }
    let Some(query_value) = body.query else {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"Missing query"})),
        ));
    };
    let Some(query) = query_value.as_str() else {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"Query must be a string"})),
        ));
    };
    if query.len() > 500 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"Query exceeds maximum length of 500 characters"})),
        ));
    }
    if !osm_query_allowed(query) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({"error":"Query contains disallowed characters"})),
        ));
    }
    for mirror in [
        "https://overpass-api.de/api/interpreter",
        "https://lz4.overpass-api.de/api/interpreter",
        "https://overpass.kumi.systems/api/interpreter",
    ] {
        let result = tokio::time::timeout(std::time::Duration::from_secs(25), async {
            state
                .http_client
                .post(mirror)
                .header("User-Agent", "WorldWideView/1.11")
                .form(&[("data", query)])
                .send()
                .await
        })
        .await;
        let Ok(Ok(response)) = result else { continue };
        let status = response.status();
        if status.is_success() {
            let Ok(data) = response.json::<Value>().await else {
                continue;
            };
            if let Some(elements) = data.get("elements") {
                return Ok(Json(json!({"data":elements})));
            }
            if let Some(remark) = data.get("remark").and_then(Value::as_str) {
                return Err((StatusCode::BAD_REQUEST, Json(json!({"error":remark}))));
            }
        } else if status.is_client_error() && status.as_u16() != 429 {
            break;
        }
    }
    Err((
        StatusCode::GATEWAY_TIMEOUT,
        Json(
            json!({"error":"All Overpass mirrors failed or timed out. The OSM servers are likely under heavy load."}),
        ),
    ))
}
