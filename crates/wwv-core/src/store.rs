use crate::{BoundingBox, GeoEntity};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

#[derive(Debug, Clone, Serialize)]
pub struct EntitySummary {
    pub total_entities: usize,
    pub layers: HashMap<String, usize>,
}

#[derive(Clone, Default)]
pub struct EntityStore {
    inner: Arc<RwLock<HashMap<String, HashMap<String, GeoEntity>>>>,
}

fn property_matches(value: &serde_json::Value, query: &str) -> bool {
    match value {
        serde_json::Value::String(text) => text.to_ascii_lowercase().contains(query),
        serde_json::Value::Number(number) => number.to_string().contains(query),
        serde_json::Value::Bool(flag) => flag.to_string().contains(query),
        serde_json::Value::Array(values) => {
            values.iter().any(|value| property_matches(value, query))
        }
        serde_json::Value::Object(object) => object.iter().any(|(key, value)| {
            key.to_ascii_lowercase().contains(query) || property_matches(value, query)
        }),
        serde_json::Value::Null => false,
    }
}

impl EntityStore {
    pub fn upsert(&self, entity: GeoEntity) {
        let mut guard = self.inner.write().expect("entity store poisoned");
        guard
            .entry(entity.plugin_id.clone())
            .or_default()
            .insert(entity.id.clone(), entity);
    }

    pub fn replace_layer(&self, layer_id: &str, entities: Vec<GeoEntity>) {
        let mut guard = self.inner.write().expect("entity store poisoned");
        let layer = guard.entry(layer_id.to_owned()).or_default();
        layer.clear();
        for entity in entities {
            layer.insert(entity.id.clone(), entity);
        }
    }

    pub fn remove(&self, layer_id: &str, entity_id: &str) -> bool {
        let mut guard = self.inner.write().expect("entity store poisoned");
        guard
            .get_mut(layer_id)
            .and_then(|layer| layer.remove(entity_id))
            .is_some()
    }

    pub fn all_entities(&self) -> Vec<GeoEntity> {
        self.inner
            .read()
            .expect("entity store poisoned")
            .values()
            .flat_map(|layer| layer.values().cloned())
            .collect()
    }

    /// Clone up to `per_layer` entities from each layer, stopping once `total`
    /// entities have been collected. Bounds snapshot payloads that would
    /// otherwise scale with total store size.
    pub fn bounded_snapshot(&self, per_layer: usize, total: usize) -> Vec<GeoEntity> {
        let guard = self.inner.read().expect("entity store poisoned");
        let mut entities = Vec::new();
        for layer in guard.values() {
            for entity in layer.values().take(per_layer.max(1)) {
                if entities.len() >= total {
                    return entities;
                }
                entities.push(entity.clone());
            }
        }
        entities
    }

    pub fn has_layer(&self, layer_id: &str) -> bool {
        self.inner
            .read()
            .expect("entity store poisoned")
            .contains_key(layer_id)
    }

    pub fn layer_entities(&self, layer_id: &str) -> Vec<GeoEntity> {
        self.inner
            .read()
            .expect("entity store poisoned")
            .get(layer_id)
            .map(|layer| layer.values().cloned().collect())
            .unwrap_or_default()
    }

    pub fn search(&self, query: &str, layer_id: Option<&str>) -> Vec<GeoEntity> {
        let query = query.to_ascii_lowercase();
        self.inner
            .read()
            .expect("entity store poisoned")
            .iter()
            .filter(|(layer, _)| layer_id.is_none_or(|wanted| *layer == wanted))
            .flat_map(|(_, entities)| entities.values())
            .filter(|entity| {
                query.is_empty()
                    || entity.id.to_ascii_lowercase().contains(&query)
                    || entity
                        .label
                        .as_deref()
                        .unwrap_or_default()
                        .to_ascii_lowercase()
                        .contains(&query)
                    || entity.properties.iter().any(|(key, value)| {
                        key != "correlationModel" && property_matches(value, &query)
                    })
            })
            .cloned()
            .collect()
    }

    pub fn region(&self, bbox: BoundingBox, layer_id: Option<&str>) -> Vec<GeoEntity> {
        self.inner
            .read()
            .expect("entity store poisoned")
            .iter()
            .filter(|(layer, _)| layer_id.is_none_or(|wanted| *layer == wanted))
            .flat_map(|(_, entities)| entities.values())
            .filter(|entity| bbox.contains(&entity.position()))
            .cloned()
            .collect()
    }

    pub fn summary(&self) -> EntitySummary {
        let guard = self.inner.read().expect("entity store poisoned");
        EntitySummary {
            total_entities: guard.values().map(HashMap::len).sum(),
            layers: guard.iter().map(|(k, v)| (k.clone(), v.len())).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn entity(id: &str, layer: &str, lon: f64) -> GeoEntity {
        GeoEntity::new(id, layer, 0.0, lon, Utc::now())
    }

    #[test]
    fn replacement_clears_stale_entities() {
        let store = EntityStore::default();
        store.replace_layer("x", vec![entity("a", "x", 1.0)]);
        store.replace_layer("x", vec![entity("b", "x", 2.0)]);
        let entities = store.layer_entities("x");
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].id, "b");
    }

    #[test]
    fn bounded_snapshot_caps_per_layer_and_total() {
        let store = EntityStore::default();
        for i in 0..5 {
            store.upsert(entity(&format!("a{i}"), "a", i as f64));
            store.upsert(entity(&format!("b{i}"), "b", i as f64));
        }
        assert_eq!(store.bounded_snapshot(2, 100).len(), 4);
        assert_eq!(store.bounded_snapshot(10, 7).len(), 7);
        assert_eq!(store.bounded_snapshot(10, 100).len(), 10);
        assert_eq!(store.bounded_snapshot(0, 100).len(), 2);
    }

    #[test]
    fn search_matches_label_or_id() {
        let store = EntityStore::default();
        let mut e = entity("abc", "x", 1.0);
        e.label = Some("Raleigh".into());
        store.upsert(e);
        assert_eq!(store.search("rale", None).len(), 1);
        assert_eq!(store.search("zz", None).len(), 0);
    }

    #[test]
    fn search_matches_nested_correlation_properties() {
        let store = EntityStore::default();
        let mut e = entity("news", "x", 1.0);
        e.properties.insert(
            "correlationKeys".into(),
            serde_json::json!(["keyword:crude-oil", "place:IR"]),
        );
        store.upsert(e);
        assert_eq!(store.search("crude-oil", None).len(), 1);
        assert_eq!(store.search("place:ir", None).len(), 1);
    }
}
