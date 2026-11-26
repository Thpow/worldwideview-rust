use crate::state::AppState;
use async_trait::async_trait;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::Json;
use axum::routing::get;
use axum::Router;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CameraFeature {
    #[serde(rename = "type")]
    pub feature_type: String,
    pub geometry: Value,
    pub properties: Value,
}

impl CameraFeature {
    fn point(lon: f64, lat: f64, properties: Value) -> Self {
        Self {
            feature_type: "Feature".into(),
            geometry: json!({"type":"Point","coordinates":[lon,lat]}),
            properties,
        }
    }
}

#[async_trait]
pub trait CameraAdapter: Send + Sync {
    fn id(&self) -> &'static str;
    fn display_name(&self) -> &'static str;
    fn region(&self) -> &'static str;
    fn cache_ttl(&self) -> Duration {
        Duration::from_secs(24 * 3600)
    }
    async fn fetch(&self, client: &reqwest::Client) -> Result<Vec<CameraFeature>, String>;
}

#[derive(Clone)]
struct CacheEntry {
    data: Vec<CameraFeature>,
    expiry: chrono::DateTime<Utc>,
    fetched_at: DateTime<Utc>,
    error: Option<String>,
}

pub struct CameraRegistry {
    adapters: Vec<Arc<dyn CameraAdapter>>,
    cache: RwLock<HashMap<String, CacheEntry>>,
}

impl CameraRegistry {
    fn new() -> Self {
        Self {
            adapters: vec![Arc::new(OsmSurveillanceAdapter)],
            cache: RwLock::new(HashMap::new()),
        }
    }
    pub fn global() -> &'static CameraRegistry {
        static REGISTRY: OnceLock<CameraRegistry> = OnceLock::new();
        REGISTRY.get_or_init(Self::new)
    }
    fn ids(&self) -> Vec<&'static str> {
        self.adapters.iter().map(|a| a.id()).collect()
    }
    fn resolve(&self, raw: Option<&str>) -> Vec<Arc<dyn CameraAdapter>> {
        match raw {
            None | Some("all") => self.adapters.clone(),
            Some("none") => vec![],
            Some(raw) => {
                let wanted = raw.split(',').map(str::trim).collect::<Vec<_>>();
                self.adapters
                    .iter()
                    .filter(|a| wanted.contains(&a.id()))
                    .cloned()
                    .collect()
            }
        }
    }
    fn metadata(&self) -> Vec<Value> {
        let cache = self.cache.read().expect("camera cache poisoned");
        self.adapters.iter().map(|a|{let c=cache.get(a.id());json!({"id":a.id(),"displayName":a.display_name(),"region":a.region(),"healthy":c.is_some_and(|e|e.error.is_none()),"lastFetchedAt":c.map(|e|e.fetched_at),"lastFeatureCount":c.map(|e|e.data.len()),"lastError":c.and_then(|e|e.error.clone())})}).collect()
    }
    async fn fetch_adapter(
        &self,
        adapter: Arc<dyn CameraAdapter>,
        client: &reqwest::Client,
    ) -> Result<Vec<CameraFeature>, String> {
        if let Some(c) = self
            .cache
            .read()
            .expect("camera cache poisoned")
            .get(adapter.id())
        {
            if Utc::now() < c.expiry {
                return Ok(c.data.clone());
            }
        }
        let fetch = adapter.fetch(client);
        match tokio::time::timeout(Duration::from_secs(4), fetch).await {
            Ok(Ok(data)) => {
                self.cache.write().expect("camera cache poisoned").insert(
                    adapter.id().into(),
                    CacheEntry {
                        data: data.clone(),
                        expiry: Utc::now()
                            + chrono::Duration::from_std(adapter.cache_ttl())
                                .unwrap_or_else(|_| chrono::Duration::hours(24)),
                        fetched_at: Utc::now(),
                        error: None,
                    },
                );
                Ok(data)
            }
            outcome => {
                let err = match outcome {
                    Ok(Err(e)) => e,
                    Err(_) => format!("Adapter {} timed out after 4000ms", adapter.id()),
                    Ok(Ok(_)) => unreachable!(),
                };
                let existing = self
                    .cache
                    .read()
                    .expect("camera cache poisoned")
                    .get(adapter.id())
                    .cloned();
                if let Some(mut old) = existing {
                    old.error = Some(err);
                    self.cache
                        .write()
                        .expect("camera cache poisoned")
                        .insert(adapter.id().into(), old.clone());
                    Ok(old.data)
                } else {
                    self.cache.write().expect("camera cache poisoned").insert(
                        adapter.id().into(),
                        CacheEntry {
                            data: vec![],
                            expiry: Utc::now() + chrono::Duration::minutes(1),
                            fetched_at: Utc::now(),
                            error: Some(err.clone()),
                        },
                    );
                    Err(err)
                }
            }
        }
    }
    async fn fetch_many(
        &self,
        adapters: Vec<Arc<dyn CameraAdapter>>,
        client: &reqwest::Client,
    ) -> Vec<CameraFeature> {
        let mut out = vec![];
        for adapter in adapters {
            if let Ok(data) = self.fetch_adapter(adapter, client).await {
                out.extend(data)
            }
        }
        out
    }
}

struct OsmSurveillanceAdapter;
const OVERPASS_QUERY: &str = r#"[out:json][timeout:25];
(
  node["man_made"="surveillance"](around:30000,37.7749,-122.4194);
  node["man_made"="surveillance"](around:30000,34.0522,-118.2437);
  node["man_made"="surveillance"](around:30000,40.7128,-74.0060);
  node["man_made"="surveillance"](around:30000,51.5074,-0.1278);
  node["man_made"="surveillance"](around:30000,48.8566,2.3522);
  node["man_made"="surveillance"](around:30000,35.6762,139.6503);
  node["man_made"="surveillance"](around:30000,35.7796,-78.6382);
);
out body 3000;"#;
#[async_trait]
impl CameraAdapter for OsmSurveillanceAdapter {
    fn id(&self) -> &'static str {
        "osm-surveillance"
    }
    fn display_name(&self) -> &'static str {
        "OSM Surveillance Points"
    }
    fn region(&self) -> &'static str {
        "Global (sampled major metros)"
    }
    fn cache_ttl(&self) -> Duration {
        Duration::from_secs(7 * 24 * 3600)
    }
    async fn fetch(&self, client: &reqwest::Client) -> Result<Vec<CameraFeature>, String> {
        let response = client
            .post("https://overpass-api.de/api/interpreter")
            .header("User-Agent", "WorldWideView/1.0")
            .form(&[("data", OVERPASS_QUERY)])
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if !response.status().is_success() {
            return Err(format!("overpass {}", response.status()));
        }
        let data = response.json::<Value>().await.map_err(|e| e.to_string())?;
        let elements = data
            .get("elements")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        Ok(elements.iter().filter(|e|e.get("type").and_then(Value::as_str)==Some("node")).filter_map(|n|{
            let lat=n.get("lat").and_then(Value::as_f64)?;let lon=n.get("lon").and_then(Value::as_f64)?;let id=n.get("id").and_then(Value::as_i64)?;let tags=n.get("tags").cloned().unwrap_or_else(||json!({}));
            let mut extra=Map::new();for (out,key) in [("operator","operator"),("surveillanceType","surveillance:type"),("cameraType","camera:type"),("cameraDirection","camera_direction")]{if let Some(v)=tags.get(key){extra.insert(out.into(),v.clone());}}extra.insert("osmId".into(),id.into());
            Some(CameraFeature::point(lon,lat,json!({"id":format!("osm-{id}"),"source":"osm-surveillance","stream":null,"streamType":null,"hls":null,"name":tags.get("name").and_then(Value::as_str).unwrap_or("Surveillance"),"country":tags.get("addr:country"),"location_description":tags.get("description").and_then(Value::as_str).unwrap_or(""),"categories":["surveillance"],"extra":extra})))
        }).collect())
    }
}

async fn camera_list() -> Json<Value> {
    Json(json!({"adapters":CameraRegistry::global().metadata()}))
}
#[derive(Deserialize)]
struct TrafficQuery {
    sources: Option<String>,
}
async fn traffic(
    State(state): State<AppState>,
    Query(query): Query<TrafficQuery>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let registry = CameraRegistry::global();
    let adapters = registry.resolve(query.sources.as_deref());
    let sources = adapters.iter().map(|a| a.id()).collect::<Vec<_>>();
    if adapters.is_empty() {
        return Ok(Json(json!({"cameras":[],"total":0,"sources":[]})));
    }
    let cameras = registry.fetch_many(adapters, &state.http_client).await;
    Ok(Json(
        json!({"cameras":cameras,"total":cameras.len(),"sources":sources}),
    ))
}
pub fn camera_router() -> Router<AppState> {
    Router::new()
        .route("/api/camera/list", get(camera_list))
        .route("/api/camera/traffic", get(traffic))
}
