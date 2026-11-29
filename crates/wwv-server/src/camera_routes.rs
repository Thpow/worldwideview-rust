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
            adapters: vec![
                Arc::new(CaltransAdapter),
                Arc::new(GdotAdapter),
                Arc::new(TflAdapter),
                Arc::new(Ny511Adapter),
                Arc::new(WsdotAdapter),
                Arc::new(NcdotAdapter),
                Arc::new(OsmSurveillanceAdapter),
            ],
            cache: RwLock::new(HashMap::new()),
        }
    }
    pub fn global() -> &'static CameraRegistry {
        static REGISTRY: OnceLock<CameraRegistry> = OnceLock::new();
        REGISTRY.get_or_init(Self::new)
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
        self.adapters.iter().map(|a|{let c=cache.get(a.id());json!({"id":a.id(),"displayName":a.display_name(),"region":a.region(),"healthy":c.is_some_and(|e|e.error.is_none()),"lastFetchedAt":c.map(|e| wwv_core::format_js_timestamp(&e.fetched_at)),"lastFeatureCount":c.map(|e|e.data.len()),"lastError":c.and_then(|e|e.error.clone())})}).collect()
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

macro_rules! simple_adapter {
    ($name:ident,$id:literal,$display:literal,$region:literal) => {
        struct $name;
        #[async_trait]
        impl CameraAdapter for $name {
            fn id(&self) -> &'static str {
                $id
            }
            fn display_name(&self) -> &'static str {
                $display
            }
            fn region(&self) -> &'static str {
                $region
            }
            async fn fetch(&self, client: &reqwest::Client) -> Result<Vec<CameraFeature>, String> {
                self.fetch_impl(client).await
            }
        }
    };
}

fn number_value(value: Option<&Value>) -> Option<f64> {
    value.and_then(|v| {
        v.as_f64()
            .or_else(|| v.as_str().and_then(|s| s.parse::<f64>().ok()))
    })
}

fn traffic_properties(
    source: &str,
    name: &str,
    stream: Value,
    hls: Value,
    region: &str,
    city: &str,
    route: &str,
    direction: &str,
    description: &str,
) -> Value {
    json!({"stream":stream,"hls":hls,"country":if source=="tfl"{"United Kingdom"}else{"United States"},"region":region,"city":city,"source":source,"name":name,"route":route,"direction":direction,"location_description":description,"categories":["traffic"]})
}

simple_adapter!(
    CaltransAdapter,
    "caltrans",
    "Caltrans (California)",
    "United States — California"
);
impl CaltransAdapter {
    async fn fetch_impl(&self, client: &reqwest::Client) -> Result<Vec<CameraFeature>, String> {
        let mut out = vec![];
        for district in 1..=12u8 {
            let url = format!(
                "https://cwwp2.dot.ca.gov/data/d{district}/cctv/cctvStatusD{district:02}.json"
            );
            let Ok(response) = client
                .get(url)
                .header("User-Agent", "WorldWideView/1.0")
                .send()
                .await
            else {
                continue;
            };
            if !response.status().is_success() {
                continue;
            }
            let Ok(data) = response.json::<Value>().await else {
                continue;
            };
            for item in data
                .get("data")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default()
            {
                let cam = item.get("cctv").cloned().unwrap_or_default();
                let loc = cam.get("location").cloned().unwrap_or_default();
                let (Some(lat), Some(lon)) = (
                    number_value(loc.get("latitude")),
                    number_value(loc.get("longitude")),
                ) else {
                    continue;
                };
                if cam.get("inService").and_then(Value::as_str) == Some("false") {
                    continue;
                }
                let hls = cam
                    .pointer("/imageData/streamingVideoURL")
                    .cloned()
                    .unwrap_or(Value::Null);
                let jpeg = cam
                    .pointer("/imageData/static/currentImageURL")
                    .cloned()
                    .unwrap_or_else(|| "".into());
                let stream = if hls.is_string() { hls.clone() } else { jpeg };
                let name = loc
                    .get("locationName")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                let region = format!(
                    "District {}, California",
                    loc.get("district").and_then(Value::as_str).unwrap_or("")
                );
                out.push(CameraFeature::point(
                    lon,
                    lat,
                    traffic_properties(
                        "caltrans",
                        name,
                        stream,
                        hls,
                        &region,
                        loc.get("nearbyPlace")
                            .and_then(Value::as_str)
                            .unwrap_or("California"),
                        loc.get("route").and_then(Value::as_str).unwrap_or(""),
                        loc.get("direction").and_then(Value::as_str).unwrap_or(""),
                        name,
                    ),
                ));
            }
        }
        Ok(out)
    }
}

simple_adapter!(
    GdotAdapter,
    "gdot",
    "GDOT (Georgia)",
    "United States — Georgia"
);
impl GdotAdapter {
    async fn fetch_impl(&self, client: &reqwest::Client) -> Result<Vec<CameraFeature>, String> {
        let base="https://services1.arcgis.com/2iUE8l8JKrP2tygQ/arcgis/rest/services/GDOT_Live_Traffic_Cameras/FeatureServer/0/query";
        let mut out = vec![];
        let mut offset = 0usize;
        loop {
            let url=format!("{base}?where=1%3D1&outFields=*&outSR=4326&f=json&resultRecordCount=2000&resultOffset={offset}");
            let response = client
                .get(url)
                .header("User-Agent", "WorldWideView/1.0")
                .send()
                .await
                .map_err(|e| e.to_string())?;
            if !response.status().is_success() {
                return Err(format!("GDOT API returned {}", response.status()));
            }
            let data = response.json::<Value>().await.map_err(|e| e.to_string())?;
            let features = data
                .get("features")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            for feature in &features {
                let attrs = feature.get("attributes").cloned().unwrap_or_default();
                let geom = feature.get("geometry").cloned().unwrap_or_default();
                let (Some(lon), Some(lat)) = (
                    geom.get("x").and_then(Value::as_f64),
                    geom.get("y").and_then(Value::as_f64),
                ) else {
                    continue;
                };
                let stream = attrs
                    .get("HLS")
                    .or_else(|| attrs.get("url"))
                    .cloned()
                    .unwrap_or_else(|| "".into());
                let dead_stream = stream.as_str().is_some_and(|v| {
                    v.contains("navigator-c2c.dot.ga.gov") || v.contains("vss5live.dot.ga.gov")
                });
                let stream = if dead_stream { Value::Null } else { stream };
                let name = attrs.get("name").and_then(Value::as_str).unwrap_or("");
                let region = format!(
                    "{} County, Georgia",
                    attrs.get("county").and_then(Value::as_str).unwrap_or("")
                );
                out.push(CameraFeature::point(
                    lon,
                    lat,
                    traffic_properties(
                        "gdot",
                        name,
                        stream.clone(),
                        attrs.get("HLS").cloned().unwrap_or(Value::Null),
                        &region,
                        attrs
                            .get("subdivision")
                            .and_then(Value::as_str)
                            .unwrap_or("Georgia"),
                        attrs.get("route").and_then(Value::as_str).unwrap_or(""),
                        attrs.get("dir").and_then(Value::as_str).unwrap_or(""),
                        attrs
                            .get("location_description")
                            .and_then(Value::as_str)
                            .unwrap_or(""),
                    ),
                ));
            }
            let more = data
                .get("exceededTransferLimit")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            offset += features.len();
            if !more || features.is_empty() {
                break;
            }
        }
        Ok(out)
    }
}

simple_adapter!(
    TflAdapter,
    "tfl",
    "TfL JamCams (London)",
    "United Kingdom — London"
);
impl TflAdapter {
    async fn fetch_impl(&self, client: &reqwest::Client) -> Result<Vec<CameraFeature>, String> {
        let response = client
            .get("https://api.tfl.gov.uk/Place/Type/JamCam")
            .header("User-Agent", "WorldWideView/1.0")
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if !response.status().is_success() {
            return Err(format!("TfL API returned {}", response.status()));
        }
        let data = response
            .json::<Vec<Value>>()
            .await
            .map_err(|e| e.to_string())?;
        Ok(data
            .iter()
            .filter_map(|raw| {
                let (Some(lat), Some(lon)) = (
                    raw.get("lat").and_then(Value::as_f64),
                    raw.get("lon").and_then(Value::as_f64),
                ) else {
                    return None;
                };
                let props = raw
                    .get("additionalProperties")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                let prop = |key: &str| {
                    props
                        .iter()
                        .find(|p| p.get("key").and_then(Value::as_str) == Some(key))
                        .and_then(|p| p.get("value").and_then(Value::as_str))
                        .unwrap_or("")
                };
                if prop("available") == "false" {
                    return None;
                }
                let image = prop("imageUrl");
                let video = prop("videoUrl");
                let stream = if !video.is_empty() {
                    json!(video)
                } else {
                    json!(image)
                };
                let name = raw
                    .get("commonName")
                    .and_then(Value::as_str)
                    .or_else(|| raw.get("id").and_then(Value::as_str))
                    .unwrap_or("");
                Some(CameraFeature::point(
                    lon,
                    lat,
                    traffic_properties(
                        "tfl",
                        name,
                        stream,
                        Value::Null,
                        "London",
                        "London",
                        prop("view"),
                        "",
                        name,
                    ),
                ))
            })
            .collect())
    }
}

simple_adapter!(
    Ny511Adapter,
    "ny511",
    "511NY (New York State)",
    "United States — New York"
);
impl Ny511Adapter {
    async fn fetch_impl(&self, client: &reqwest::Client) -> Result<Vec<CameraFeature>, String> {
        let key = std::env::var("NY511_API_KEY").unwrap_or_else(|_| "test".into());
        let url = format!(
            "https://511ny.org/api/getcameras?key={}&format=json",
            urlencoding::encode(&key)
        );
        let response = client
            .get(url)
            .header("User-Agent", "WorldWideView/1.0")
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if !response.status().is_success() {
            return Err(format!("511NY API returned {}", response.status()));
        }
        let data = response
            .json::<Vec<Value>>()
            .await
            .map_err(|e| e.to_string())?;
        Ok(data
            .iter()
            .filter_map(|c| {
                if c.get("Disabled").and_then(Value::as_bool).unwrap_or(false)
                    || c.get("Blocked").and_then(Value::as_bool).unwrap_or(false)
                {
                    return None;
                }
                let (Some(lat), Some(lon)) = (
                    c.get("Latitude").and_then(Value::as_f64),
                    c.get("Longitude").and_then(Value::as_f64),
                ) else {
                    return None;
                };
                let hls = c.get("VideoUrl").cloned().unwrap_or(Value::Null);
                let stream = if hls.is_string() {
                    hls.clone()
                } else {
                    c.get("Url").cloned().unwrap_or_else(|| "".into())
                };
                let roadway = c.get("RoadwayName").and_then(Value::as_str).unwrap_or("");
                let name = c.get("ID").and_then(Value::as_str).unwrap_or("");
                let direction = c
                    .get("DirectionOfTravel")
                    .and_then(Value::as_str)
                    .filter(|v| *v != "Unknown")
                    .unwrap_or("");
                Some(CameraFeature::point(
                    lon,
                    lat,
                    traffic_properties(
                        "ny511",
                        name,
                        stream,
                        hls,
                        "New York",
                        "New York",
                        roadway,
                        direction,
                        c.get("Name").and_then(Value::as_str).unwrap_or(""),
                    ),
                ))
            })
            .collect())
    }
}

simple_adapter!(
    WsdotAdapter,
    "wsdot",
    "WSDOT (Washington State)",
    "United States — Washington"
);
impl WsdotAdapter {
    async fn fetch_impl(&self, client: &reqwest::Client) -> Result<Vec<CameraFeature>, String> {
        let Ok(key) = std::env::var("WSDOT_API_KEY") else {
            return Ok(vec![]);
        };
        let url=format!("https://wsdot.wa.gov/Traffic/api/HighwayCameras/HighwayCamerasREST.svc/GetCamerasAsJson?AccessCode={}",urlencoding::encode(&key));
        let response = client
            .get(url)
            .header("User-Agent", "WorldWideView/1.0")
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if !response.status().is_success() {
            return Err(format!("WSDOT API returned {}", response.status()));
        }
        let data = response
            .json::<Vec<Value>>()
            .await
            .map_err(|e| e.to_string())?;
        Ok(data
            .iter()
            .filter_map(|c| {
                if !c.get("IsActive").and_then(Value::as_bool).unwrap_or(false) {
                    return None;
                }
                let lat = c
                    .get("DisplayLatitude")
                    .and_then(Value::as_f64)
                    .or_else(|| {
                        c.pointer("/CameraLocation/Latitude")
                            .and_then(Value::as_f64)
                    })?;
                let lon = c
                    .get("DisplayLongitude")
                    .and_then(Value::as_f64)
                    .or_else(|| {
                        c.pointer("/CameraLocation/Longitude")
                            .and_then(Value::as_f64)
                    })?;
                let stream = c.get("ImageURL").cloned().unwrap_or_else(|| "".into());
                if stream.as_str().is_none_or(str::is_empty) {
                    return None;
                }
                let owner = c.get("CameraOwner").and_then(Value::as_str).unwrap_or("");
                let odot = owner.to_ascii_lowercase().contains("odot")
                    || owner.to_ascii_lowercase().contains("tripcheck");
                let name = c.get("Title").and_then(Value::as_str).unwrap_or("Camera");
                Some(CameraFeature::point(
                    lon,
                    lat,
                    traffic_properties(
                        "wsdot",
                        name,
                        stream,
                        Value::Null,
                        if odot { "Oregon" } else { "Washington" },
                        if odot { "Oregon" } else { "Washington" },
                        c.pointer("/CameraLocation/RoadName")
                            .and_then(Value::as_str)
                            .unwrap_or(""),
                        c.pointer("/CameraLocation/Direction")
                            .and_then(Value::as_str)
                            .unwrap_or(""),
                        name,
                    ),
                ))
            })
            .collect())
    }
}

simple_adapter!(
    NcdotAdapter,
    "ncdot",
    "NCDOT (North Carolina)",
    "United States — North Carolina"
);
impl NcdotAdapter {
    async fn fetch_impl(&self, client: &reqwest::Client) -> Result<Vec<CameraFeature>, String> {
        let response = client
            .get("https://eapps.ncdot.gov/services/traffic-prod/v1/cameras")
            .header("User-Agent", "WorldWideView/1.0")
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if !response.status().is_success() {
            return Err(format!("NCDOT bulk {}", response.status()));
        }
        let bulk = response
            .json::<Vec<Value>>()
            .await
            .map_err(|e| e.to_string())?;
        use futures_util::StreamExt;
        let details = futures_util::stream::iter(
            bulk.into_iter()
                .filter_map(|b| b.get("id").and_then(Value::as_i64))
                .map(|id| {
                    let client = client.clone();
                    async move {
                        let url = format!(
                            "https://eapps.ncdot.gov/services/traffic-prod/v1/cameras/{id}"
                        );
                        let response = client
                            .get(url)
                            .header("User-Agent", "WorldWideView/1.0")
                            .send()
                            .await
                            .ok()?;
                        if !response.status().is_success() {
                            return None;
                        }
                        response.json::<Value>().await.ok()
                    }
                }),
        )
        .buffer_unordered(20)
        .collect::<Vec<_>>()
        .await;
        Ok(details.into_iter().flatten().filter_map(|d|{
            if d.get("status").and_then(Value::as_str).is_some_and(|v|v!="OK"){return None}
            let (Some(lat),Some(lon))=(d.get("latitude").and_then(Value::as_f64),d.get("longitude").and_then(Value::as_f64))else{return None};
            let stream=d.get("imageURL").cloned().unwrap_or(Value::Null);if !stream.is_string(){return None}
            let id=d.get("id").and_then(Value::as_i64).unwrap_or_default();
            let name=d.get("displayName").or_else(||d.get("locationName")).and_then(Value::as_str).unwrap_or("NCDOT camera");
            let mut props=traffic_properties("ncdot",name,stream,Value::Null,"North Carolina","North Carolina","", "",d.get("locationName").and_then(Value::as_str).unwrap_or(""));
            props["id"]=format!("ncdot-{id}").into();props["streamType"]="image".into();
            props["extra"]=json!({"mileMarker":d.get("mileMarker"),"roadId":d.get("roadId"),"countyId":d.get("countyId"),"ncdotStatus":d.get("status")});
            Some(CameraFeature::point(lon,lat,props))
        }).collect())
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
