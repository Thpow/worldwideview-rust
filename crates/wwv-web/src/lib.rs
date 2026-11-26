//! Rust/WASM browser application for WorldWideView.
//!
//! Cesium itself remains a vendored JavaScript engine, but application state,
//! stream handling, entity reconciliation, layer UI, and rendering decisions
//! live in Rust. JavaScript is limited to a narrow Cesium bridge.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use wwv_core::{GeoEntity, RenderingConfig};

pub mod budget;
pub mod filters;
pub mod globe_command;
pub mod playback;
pub mod state;
pub mod timeline_sync;
pub mod ws_protocol;
use budget::{apply_entity_budget, resolve_layer_budget};
use state::AppStore;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = WwvCesiumBridge, js_name = initGlobe)]
    fn init_globe();
    #[wasm_bindgen(js_namespace = WwvCesiumBridge, js_name = syncEntities)]
    fn sync_entities(rows: JsValue);
    #[wasm_bindgen(js_namespace = WwvCesiumBridge, js_name = upsertEntity)]
    fn upsert_entity(entity: JsValue);
    #[wasm_bindgen(js_namespace = WwvCesiumBridge, js_name = removeEntity)]
    fn remove_entity(key: &str);
    #[wasm_bindgen(js_namespace = WwvCesiumBridge, js_name = clearEntities)]
    fn clear_entities();
    #[wasm_bindgen(js_namespace = WwvCesiumBridge, js_name = setHighlight)]
    fn set_highlight(selected: &str, hovered: &str);
    #[wasm_bindgen(js_namespace = console)]
    fn warn(value: &str);
}

#[derive(Debug, Deserialize)]
struct ManifestSummary {
    id: String,
    name: String,
    #[serde(default)]
    rendering: Option<RenderingConfig>,
}

#[derive(Default)]
struct FrontendState {
    store: AppStore,
    layer_names: BTreeMap<String, String>,
    layer_renderings: BTreeMap<String, RenderingConfig>,
}

impl FrontendState {
    fn key(entity: &GeoEntity) -> String {
        format!("{}/{}", entity.plugin_id, entity.id)
    }

    fn apply_budget_to_layer(&mut self, layer_id: &str) {
        let Some(entities) = self.store.entities_by_plugin.get(layer_id).cloned() else {
            return;
        };
        let budget = resolve_layer_budget(layer_id, &self.store.data_config.plugin_settings);
        let result = apply_entity_budget(entities, budget);
        self.store
            .entities_by_plugin
            .insert(layer_id.to_owned(), result.kept.clone());
        self.store.init_layer(layer_id, true);
        self.store.set_entity_count(layer_id, result.total_count);
        if let Some(layer) = self.store.layers.get_mut(layer_id) {
            layer.budget_cap = Some(result.budget_cap);
            layer.rendered_count = Some(result.kept.len());
            layer.budget_exceeded = Some(result.budget_exceeded);
        }
    }

    fn replace_all(&mut self, entities: Vec<GeoEntity>) {
        self.store.entities_by_plugin.clear();
        for entity in entities {
            self.store
                .entities_by_plugin
                .entry(entity.plugin_id.clone())
                .or_default()
                .push(entity);
        }
        let layer_ids = self
            .store
            .entities_by_plugin
            .keys()
            .cloned()
            .collect::<Vec<_>>();
        for layer_id in layer_ids {
            self.apply_budget_to_layer(&layer_id);
        }
    }

    fn replace_layer(&mut self, layer_id: &str, entities: Vec<GeoEntity>) {
        self.store
            .entities_by_plugin
            .insert(layer_id.to_owned(), entities);
        self.apply_budget_to_layer(layer_id);
    }

    fn upsert(&mut self, entity: GeoEntity) {
        let plugin_id = entity.plugin_id.clone();
        let entities = self
            .store
            .entities_by_plugin
            .entry(plugin_id.clone())
            .or_default();
        if let Some(existing) = entities
            .iter_mut()
            .find(|existing| existing.id == entity.id)
        {
            *existing = entity;
        } else {
            entities.push(entity);
        }
        self.apply_budget_to_layer(&plugin_id);
    }

    fn remove(&mut self, layer_id: &str, entity_id: &str) {
        if let Some(entities) = self.store.entities_by_plugin.get_mut(layer_id) {
            entities.retain(|entity| entity.id != entity_id);
        }
        self.apply_budget_to_layer(layer_id);
    }

    fn layer_counts(&self) -> BTreeMap<String, usize> {
        self.store
            .entities_by_plugin
            .iter()
            .map(|(plugin_id, entities)| (plugin_id.clone(), entities.len()))
            .collect()
    }

    fn entity_count(&self) -> usize {
        self.store.entities_by_plugin.values().map(Vec::len).sum()
    }

    fn entities(&self) -> Vec<&GeoEntity> {
        self.store
            .entities_by_plugin
            .iter()
            .filter(|(plugin_id, _)| {
                self.store
                    .layers
                    .get(*plugin_id)
                    .is_some_and(|layer| layer.enabled)
            })
            .flat_map(|(_, entities)| entities)
            .collect()
    }
}

thread_local! {
    static APP_STATE: RefCell<Option<Rc<RefCell<FrontendState>>>> = const { RefCell::new(None) };
}

fn document() -> web_sys::Document {
    web_sys::window()
        .expect("window")
        .document()
        .expect("document")
}

fn set_text(id: &str, text: &str) {
    if let Some(element) = document().get_element_by_id(id) {
        element.set_text_content(Some(text));
    }
}

fn set_connection(online: bool) {
    if let Some(dot) = document().get_element_by_id("connectionDot") {
        let _ = dot.set_attribute("class", if online { "dot online" } else { "dot offline" });
    }
    set_text(
        "connectionText",
        if online { "live" } else { "reconnecting" },
    );
}

fn render_options(entity: &GeoEntity, rendering: Option<&RenderingConfig>) -> Value {
    let color = rendering
        .and_then(|config| config.color.clone())
        .unwrap_or_else(|| "#3b82f6".into());
    let entity_type = rendering
        .map(|config| config.entity_type.as_str())
        .unwrap_or("point");
    let entity_type = if entity_type == "billboard" {
        "billboard"
    } else {
        "point"
    };
    let size = if rendering.and_then(|config| config.max_entities).is_some() {
        Value::Null
    } else {
        Value::from(6)
    };
    serde_json::json!({
        "type": entity_type,
        "color": color,
        "size": size,
        "iconUrl": rendering.and_then(|config| config.icon.clone()),
        "labelText": entity.label,
    })
}

fn render_entities(state: &FrontendState) {
    let mut entities = state.entities();
    entities.sort_by(|a, b| FrontendState::key(a).cmp(&FrontendState::key(b)));
    let rows = entities
        .into_iter()
        .map(|entity| {
            serde_json::json!({
                "key": FrontendState::key(entity),
                "entity": entity,
                "render": render_options(entity, state.layer_renderings.get(&entity.plugin_id)),
            })
        })
        .collect::<Vec<_>>();
    let value = Value::Array(rows)
        .serialize(&serde_wasm_bindgen::Serializer::json_compatible())
        .unwrap_or(JsValue::NULL);
    sync_entities(value);
}

fn render_details(state: &FrontendState) {
    let Some(panel) = document().get_element_by_id("detailsPanel") else {
        return;
    };
    let classes = panel.class_list();
    let Some(entity) = state.store.selected_entity.as_ref() else {
        let _ = classes.add_1("hidden");
        set_text("detailsContent", "");
        return;
    };
    let _ = classes.remove_1("hidden");
    let properties =
        serde_json::to_string_pretty(&entity.properties).unwrap_or_else(|_| "{}".into());
    let details = format!(
        "{}

Plugin
{}

Entity ID
{}

Position
lat {:.5} · lon {:.5}
alt {}

Motion
heading {} · speed {}

Timestamp
{}

Properties
{}",
        entity.label.as_deref().unwrap_or("Unnamed entity"),
        entity.plugin_id,
        entity.id,
        entity.latitude,
        entity.longitude,
        entity
            .altitude
            .map(|value| format!("{value:.0} m"))
            .unwrap_or_else(|| "—".into()),
        entity
            .heading
            .map(|value| format!("{value:.1}°"))
            .unwrap_or_else(|| "—".into()),
        entity
            .speed
            .map(|value| format!("{value:.1}"))
            .unwrap_or_else(|| "—".into()),
        entity.timestamp.to_rfc3339(),
        properties
    );
    set_text("detailsContent", &details);
}

fn render_ui(state: &FrontendState) {
    set_text("entityCount", &state.entity_count().to_string());
    render_details(state);
    let Some(list) = document().get_element_by_id("layerList") else {
        return;
    };
    list.set_inner_html("");
    let counts = state.layer_counts();
    let mut ids = state.layer_names.keys().cloned().collect::<Vec<_>>();
    for id in counts.keys() {
        if !ids.contains(id) {
            ids.push(id.clone())
        }
    }
    for id in ids {
        let Ok(section) = document().create_element("section") else {
            continue;
        };
        section.set_class_name("layer");
        let _ = section.set_attribute("data-plugin-id", &id);
        let Ok(title) = document().create_element("strong") else {
            continue;
        };
        title.set_text_content(Some(
            state
                .layer_names
                .get(&id)
                .map(String::as_str)
                .unwrap_or(&id),
        ));
        let Ok(count) = document().create_element("span") else {
            continue;
        };
        count.set_text_content(Some(&format!(
            "{} entities",
            counts.get(&id).copied().unwrap_or(0)
        )));
        let Ok(toggle) = document().create_element("button") else {
            continue;
        };
        let enabled = state
            .store
            .layers
            .get(&id)
            .is_some_and(|layer| layer.enabled);
        toggle.set_class_name(if enabled {
            "layer-toggle active"
        } else {
            "layer-toggle"
        });
        toggle.set_text_content(Some(if enabled { "enabled" } else { "disabled" }));
        let _ = section.append_child(&title);
        let _ = section.append_child(&count);
        let _ = section.append_child(&toggle);
        let _ = list.append_child(&section);
    }
}

fn sync(state: &Rc<RefCell<FrontendState>>) {
    let borrowed = state.borrow();
    render_entities(&borrowed);
    render_ui(&borrowed);
}

async fn fetch_json(url: &str) -> Result<Value, String> {
    let window = web_sys::window().ok_or("missing window")?;
    let response_value = wasm_bindgen_futures::JsFuture::from(window.fetch_with_str(url))
        .await
        .map_err(|_| "fetch failed".to_string())?;
    let response: web_sys::Response = response_value.dyn_into().map_err(|_| "invalid response")?;
    let json_promise = response.json().map_err(|_| "json unavailable")?;
    let value = wasm_bindgen_futures::JsFuture::from(json_promise)
        .await
        .map_err(|_| "json parse failed")?;
    serde_wasm_bindgen::from_value(value).map_err(|err| err.to_string())
}

async fn refresh_layers(state: Rc<RefCell<FrontendState>>) {
    match fetch_json("/api/layers").await {
        Ok(Value::Array(rows)) => {
            for row in rows {
                if let Ok(manifest) = serde_json::from_value::<ManifestSummary>(row) {
                    let mut borrowed = state.borrow_mut();
                    borrowed.store.init_layer(&manifest.id, true);
                    if let Some(rendering) = manifest.rendering {
                        borrowed
                            .layer_renderings
                            .insert(manifest.id.clone(), rendering);
                    }
                    borrowed.layer_names.insert(manifest.id, manifest.name);
                }
            }
            sync(&state);
        }
        Ok(_) => {}
        Err(err) => warn(&format!("layer refresh failed: {err}")),
    }
}

fn entities_from_value(value: Option<&Value>) -> Vec<GeoEntity> {
    value
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|row| serde_json::from_value(row).ok())
        .collect()
}

fn apply_stream_event(state: Rc<RefCell<FrontendState>>, event: Value) {
    let event_type = event
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or_default();
    match event_type {
        "ready" => {
            state
                .borrow_mut()
                .replace_all(entities_from_value(event.get("entities")));
            sync(&state);
        }
        "snapshot" => {
            let layer = event
                .get("layer_id")
                .or_else(|| event.get("layerId"))
                .and_then(Value::as_str)
                .unwrap_or_default();
            if !layer.is_empty() {
                state
                    .borrow_mut()
                    .replace_layer(layer, entities_from_value(event.get("entities")));
                sync(&state);
            }
        }
        "upsert" => {
            if let Some(row) = event.get("entity") {
                if let Ok(entity) = serde_json::from_value::<GeoEntity>(row.clone()) {
                    state.borrow_mut().upsert(entity);
                    sync(&state);
                }
            }
        }
        "remove" => {
            let layer = event
                .get("layer_id")
                .or_else(|| event.get("layerId"))
                .and_then(Value::as_str)
                .unwrap_or_default();
            let entity = event
                .get("entity_id")
                .or_else(|| event.get("entityId"))
                .and_then(Value::as_str)
                .unwrap_or_default();
            if !layer.is_empty() && !entity.is_empty() {
                state.borrow_mut().remove(layer, entity);
                sync(&state);
            }
        }
        _ => {}
    }
}

fn connect(state: Rc<RefCell<FrontendState>>) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let protocol = window
        .location()
        .protocol()
        .unwrap_or_else(|_| "http:".into());
    let host = window
        .location()
        .host()
        .unwrap_or_else(|_| "localhost".into());
    let scheme = if protocol == "https:" { "wss" } else { "ws" };
    let Ok(socket) = web_sys::WebSocket::new(&format!("{scheme}://{host}/api/stream")) else {
        return;
    };

    let on_open = Closure::<dyn FnMut()>::new(move || set_connection(true));
    socket.set_onopen(Some(on_open.as_ref().unchecked_ref()));
    on_open.forget();

    let message_state = state.clone();
    let on_message =
        Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |event: web_sys::MessageEvent| {
            if let Some(text) = event.data().as_string() {
                match serde_json::from_str::<Value>(&text) {
                    Ok(value) => apply_stream_event(message_state.clone(), value),
                    Err(err) => warn(&format!("invalid stream event: {err}")),
                }
            }
        });
    socket.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
    on_message.forget();

    let reconnect_state = state.clone();
    let on_close = Closure::<dyn FnMut()>::new(move || {
        set_connection(false);
        let retry_state = reconnect_state.clone();
        let closure = Closure::<dyn FnMut()>::once(move || connect(retry_state));
        let _ = web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                closure.as_ref().unchecked_ref(),
                2500,
            );
        closure.forget();
    });
    socket.set_onclose(Some(on_close.as_ref().unchecked_ref()));
    on_close.forget();
    Box::leak(Box::new(socket));
}

#[wasm_bindgen(js_name = selectEntity)]
pub fn select_entity(key: String) {
    APP_STATE.with(|slot| {
        let Some(state) = slot.borrow().as_ref().cloned() else {
            return;
        };
        if key.is_empty() {
            state.borrow_mut().store.set_selected_entity(None);
        } else {
            let selected = {
                let borrowed = state.borrow();
                borrowed
                    .entities()
                    .into_iter()
                    .find(|entity| FrontendState::key(entity) == key)
                    .cloned()
            };
            state.borrow_mut().store.set_selected_entity(selected);
        }
        sync(&state);
        let selected_key = state
            .borrow()
            .store
            .selected_entity
            .as_ref()
            .map(FrontendState::key)
            .unwrap_or_default();
        set_highlight(&selected_key, "");
    });
}

#[wasm_bindgen(start)]
pub fn start() {
    init_globe();
    let state = Rc::new(RefCell::new(FrontendState::default()));
    APP_STATE.with(|slot| *slot.borrow_mut() = Some(state.clone()));
    let refresh_state = state.clone();
    spawn_local(async move { refresh_layers(refresh_state).await });
    if let Some(button) = document().get_element_by_id("refreshButton") {
        let click_state = state.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            let refresh_state = click_state.clone();
            spawn_local(async move { refresh_layers(refresh_state).await });
        });
        button.set_attribute("onclick", "").ok();
        let _ = button.dyn_ref::<web_sys::HtmlElement>().map(|element| {
            element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        });
        onclick.forget();
    }
    if let Some(list) = document().get_element_by_id("layerList") {
        let click_state = state.clone();
        let onclick =
            Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |event: web_sys::MouseEvent| {
                let Some(target) = event.target() else {
                    return;
                };
                let Ok(element) = target.dyn_into::<web_sys::Element>() else {
                    return;
                };
                let Ok(Some(button)) = element.closest(".layer-toggle") else {
                    return;
                };
                let Ok(Some(section)) = button.closest("[data-plugin-id]") else {
                    return;
                };
                let Some(plugin_id) = section.get_attribute("data-plugin-id") else {
                    return;
                };
                let enabled = click_state
                    .borrow()
                    .store
                    .layers
                    .get(&plugin_id)
                    .is_some_and(|layer| layer.enabled);
                click_state
                    .borrow_mut()
                    .store
                    .set_layer_active(&plugin_id, !enabled);
                sync(&click_state);
            });
        if let Some(element) = list.dyn_ref::<web_sys::HtmlElement>() {
            element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        }
        onclick.forget();
    }
    if let Some(button) = document().get_element_by_id("detailsClose") {
        let click_state = state.clone();
        let onclick = Closure::<dyn FnMut()>::new(move || {
            select_entity(String::new());
            sync(&click_state);
        });
        if let Some(element) = button.dyn_ref::<web_sys::HtmlElement>() {
            element.set_onclick(Some(onclick.as_ref().unchecked_ref()));
        }
        onclick.forget();
    }
    connect(state);
}
