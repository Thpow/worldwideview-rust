use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::Json;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::state::AppState;

const EARTHQUAKE_FEED_URL: &str =
    "https://earthquake.usgs.gov/earthquakes/feed/v1.0/summary/all_day.geojson";
const WTIA_URL: &str = "https://api.wheretheiss.at/v1/satellites/25544";
const WTIA_POSITIONS_URL: &str = "https://api.wheretheiss.at/v1/satellites/25544/positions";
const WTIA_TLE_URL: &str = "https://api.wheretheiss.at/v1/satellites/25544/tles/latest";
const MAX_TIMESTAMPS: usize = 10;

async fn fetch_upstream_json(
    client: &reqwest::Client,
    url: &str,
    accept: &str,
) -> Result<Value, StatusCode> {
    let response = client
        .get(url)
        .header("accept", accept)
        .header("user-agent", "WorldWideView/1.0")
        .send()
        .await
        .map_err(|_| StatusCode::BAD_GATEWAY)?;
    if !response.status().is_success() {
        return Err(StatusCode::BAD_GATEWAY);
    }
    response.json().await.map_err(|_| StatusCode::BAD_GATEWAY)
}

fn error_response(message: &str, status: StatusCode) -> (StatusCode, Json<Value>) {
    (status, Json(json!({ "error": message })))
}

fn finite_number(value: Option<&Value>) -> bool {
    value.and_then(Value::as_f64).is_some_and(f64::is_finite)
}

fn valid_earthquake_feature(feature: &Value) -> bool {
    let valid_coordinates = feature
        .pointer("/geometry/coordinates")
        .and_then(Value::as_array)
        .is_some_and(|coordinates| {
            coordinates.len() >= 2
                && finite_number(coordinates.first())
                && finite_number(coordinates.get(1))
        });
    valid_coordinates && finite_number(feature.pointer("/properties/time"))
}

/// Direct translation of upstream GET /api/earthquake.
pub async fn earthquake_feed(
    State(state): State<AppState>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let data = fetch_upstream_json(
        &state.http_client,
        EARTHQUAKE_FEED_URL,
        "application/geo+json, application/json",
    )
    .await
    .map_err(|status| error_response("Failed to fetch earthquake feed", status))?;

    let features = data
        .get("features")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(valid_earthquake_feature)
        .collect::<Vec<_>>();

    Ok(Json(json!({
        "type": "FeatureCollection",
        "metadata": data.get("metadata"),
        "bbox": data.get("bbox"),
        "features": features,
    })))
}

fn valid_iss_response(data: &Value) -> bool {
    finite_number(data.get("latitude"))
        && finite_number(data.get("longitude"))
        && finite_number(data.get("altitude"))
        && finite_number(data.get("velocity"))
        && finite_number(data.get("timestamp"))
}

/// Direct translation of upstream GET /api/iss.
pub async fn iss_position(
    State(state): State<AppState>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let data = fetch_upstream_json(&state.http_client, WTIA_URL, "application/json")
        .await
        .map_err(|status| error_response("Failed to fetch ISS position", status))?;

    if !valid_iss_response(&data) {
        return Err(error_response(
            "Invalid ISS position data",
            StatusCode::BAD_GATEWAY,
        ));
    }

    Ok(Json(json!({
        "id": data.get("id"),
        "name": data.get("name"),
        "latitude": data.get("latitude"),
        "longitude": data.get("longitude"),
        "altitude": data.get("altitude"),
        "velocity": data.get("velocity"),
        "visibility": data.get("visibility"),
        "footprint": data.get("footprint"),
        "timestamp": data.get("timestamp"),
        "units": data.get("units"),
    })))
}

#[derive(Debug, Deserialize)]
pub struct IssPositionsQuery {
    timestamps: Option<String>,
}

fn valid_position(item: &Value) -> bool {
    valid_iss_response(item)
}

/// Direct translation of upstream GET /api/iss/positions.
pub async fn iss_positions(
    State(state): State<AppState>,
    Query(query): Query<IssPositionsQuery>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let Some(timestamps_param) = query.timestamps else {
        return Err(error_response(
            "Missing required 'timestamps' query parameter",
            StatusCode::BAD_REQUEST,
        ));
    };
    let timestamps = timestamps_param
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()))
        .collect::<Vec<_>>();

    if timestamps.is_empty() {
        return Err(error_response(
            "No valid timestamps provided",
            StatusCode::BAD_REQUEST,
        ));
    }
    if timestamps.len() > MAX_TIMESTAMPS {
        return Err(error_response(
            &format!("Maximum {MAX_TIMESTAMPS} timestamps allowed per request"),
            StatusCode::BAD_REQUEST,
        ));
    }

    let url = format!(
        "{}?timestamps={}&units=kilometers",
        WTIA_POSITIONS_URL,
        timestamps.join(",")
    );
    let data = fetch_upstream_json(&state.http_client, &url, "application/json")
        .await
        .map_err(|status| error_response("Failed to fetch ISS positions", status))?;

    let positions = data
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(valid_position)
        .map(|position| {
            json!({
                "latitude": position.get("latitude"),
                "longitude": position.get("longitude"),
                "altitude": position.get("altitude"),
                "velocity": position.get("velocity"),
                "visibility": position.get("visibility"),
                "timestamp": position.get("timestamp"),
            })
        })
        .collect::<Vec<_>>();

    Ok(Json(json!({ "positions": positions })))
}

fn valid_tle(data: &Value) -> bool {
    data.get("line1")
        .and_then(Value::as_str)
        .is_some_and(|line| !line.is_empty())
        && data
            .get("line2")
            .and_then(Value::as_str)
            .is_some_and(|line| !line.is_empty())
        && finite_number(data.get("tle_timestamp"))
}

/// Direct translation of upstream GET /api/iss/tle.
pub async fn iss_tle(
    State(state): State<AppState>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let data = fetch_upstream_json(&state.http_client, WTIA_TLE_URL, "application/json")
        .await
        .map_err(|status| error_response("Failed to fetch ISS TLE data", status))?;

    if !valid_tle(&data) {
        return Err(error_response(
            "Invalid ISS TLE data",
            StatusCode::BAD_GATEWAY,
        ));
    }

    Ok(Json(json!({
        "id": data.get("id"),
        "name": data.get("name"),
        "header": data.get("header"),
        "line1": data.get("line1"),
        "line2": data.get("line2"),
        "tleTimestamp": data.get("tle_timestamp"),
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Mirrors upstream src/plugins/iss/issTle.test.ts validation cases: the
    // route 502s whenever the upstream body lacks non-empty line1/line2 or a
    // finite tle_timestamp.
    fn tle_payload() -> Value {
        json!({
            "requested_timestamp": 1778894871,
            "tle_timestamp": 1778772971,
            "id": "25544",
            "name": "iss",
            "header": "ISS (ZARYA)",
            "line1": "1 25544U 98067A   26134.65013167  .00004878  00000+0  95926-4 0  9996",
            "line2": "2 25544  51.6311 106.1165 0007514  58.4526 301.7195 15.49215603566555",
        })
    }

    #[test]
    fn valid_tle_accepts_upstream_shape() {
        assert!(valid_tle(&tle_payload()));
    }

    #[test]
    fn valid_tle_rejects_empty_lines() {
        let mut data = tle_payload();
        data["line1"] = json!("");
        assert!(!valid_tle(&data));
        let mut data = tle_payload();
        data["line2"] = json!("");
        assert!(!valid_tle(&data));
    }

    #[test]
    fn valid_tle_rejects_null_body() {
        assert!(!valid_tle(&Value::Null));
    }

    #[test]
    fn valid_tle_rejects_missing_or_nonfinite_timestamp() {
        let mut data = tle_payload();
        data.as_object_mut().unwrap().remove("tle_timestamp");
        assert!(!valid_tle(&data));
        let mut data = tle_payload();
        data["tle_timestamp"] = json!("1778772971");
        assert!(!valid_tle(&data));
        let mut data = tle_payload();
        data["tle_timestamp"] = json!(null);
        assert!(!valid_tle(&data));
    }
}
