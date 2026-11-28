//! Direct Rust translation of upstream `src/lib/globeState.ts`.

use crate::state::{AppStore, LayerState, TimeWindow};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GlobeViewport {
    pub lat: f64,
    pub lon: f64,
    pub altitude: f64,
    pub heading: f64,
    pub pitch: f64,
    pub roll: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GlobeStateSnapshot {
    pub viewport: GlobeViewport,
    pub layers: BTreeMap<String, LayerState>,
    pub timeline: Value,
    #[serde(rename = "selectedEntity")]
    pub selected_entity: Option<String>,
    #[serde(rename = "lastUpdate")]
    pub last_update: i64,
}

pub fn time_window_value(window: TimeWindow) -> &'static str {
    match window {
        TimeWindow::OneHour => "1h",
        TimeWindow::SixHours => "6h",
        TimeWindow::TwentyFourHours => "24h",
        TimeWindow::FortyEightHours => "48h",
        TimeWindow::SevenDays => "7d",
    }
}

pub fn build_globe_snapshot(state: &AppStore) -> GlobeStateSnapshot {
    GlobeStateSnapshot {
        viewport: GlobeViewport {
            lat: state.camera_lat,
            lon: state.camera_lon,
            altitude: state.camera_alt,
            heading: state.camera_heading,
            pitch: state.camera_pitch,
            roll: state.camera_roll,
        },
        layers: state.layers.clone(),
        timeline: json!({
            "currentTime": state.current_time.to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
            "timeWindow": time_window_value(state.time_window),
            "isPlaybackMode": state.is_playback_mode,
            "playbackTime": state.playback_time,
            "playbackSpeed": state.playback_speed,
        }),
        selected_entity: state
            .selected_entity
            .as_ref()
            .map(|entity| format!("{}:{}", entity.plugin_id, entity.id)),
        last_update: chrono::Utc::now().timestamp_millis(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wwv_core::GeoEntity;

    #[test]
    fn snapshot_matches_upstream_wire_shape() {
        let mut store = AppStore::default();
        store.set_camera_position(37.7, -122.4, 500_000.0, 1.0, -90.0, 0.0);
        store.selected_entity = Some(GeoEntity::new(
            "entity",
            "plugin",
            1.0,
            2.0,
            chrono::Utc::now(),
        ));
        let value = serde_json::to_value(build_globe_snapshot(&store)).unwrap();
        assert_eq!(value["viewport"]["lat"], 37.7);
        assert_eq!(value["timeline"]["timeWindow"], "24h");
        assert!(value["timeline"]["currentTime"]
            .as_str()
            .unwrap()
            .ends_with("Z"));
        assert_eq!(value["timeline"]["currentTime"].as_str().unwrap().len(), 24);
        assert_eq!(value["selectedEntity"], "plugin:entity");
        assert!(value["lastUpdate"].is_number());
        store.init_layer("test-layer", true);
        let value = serde_json::to_value(build_globe_snapshot(&store)).unwrap();
        let layer = &value["layers"]["test-layer"];
        assert!(layer.get("entityCount").is_some());
        assert!(layer.get("entity_count").is_none());
        assert!(layer.get("fetchedAt").is_none());
    }
}
