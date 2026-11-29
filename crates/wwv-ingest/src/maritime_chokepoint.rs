use crate::support::{as_f64, as_string, parse_timestamp_str};
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, NaiveDate, Utc};
use serde_json::{json, Map, Value};
use std::collections::HashSet;
use wwv_core::GeoEntity;

fn text(value: Option<&Value>) -> Option<String> {
    as_string(value)
}

fn day_timestamp(value: &str) -> Option<DateTime<Utc>> {
    let date = NaiveDate::parse_from_str(value, "%Y-%m-%d").ok()?;
    let time = date.and_hms_opt(12, 0, 0)?;
    Some(DateTime::from_naive_utc_and_offset(time, Utc))
}

fn row_timestamp(row: &Value) -> DateTime<Utc> {
    text(row.get("day"))
        .and_then(|value| day_timestamp(&value))
        .or_else(|| text(row.get("detected_at")).and_then(|value| parse_timestamp_str(&value)))
        .or_else(|| text(row.get("arrived")).and_then(|value| parse_timestamp_str(&value)))
        .unwrap_or_else(Utc::now)
}

fn number(row: &Value, key: &str) -> Option<f64> {
    as_f64(row.get(key))
}

fn insert_number(properties: &mut Map<String, Value>, row: &Value, source: &str, target: &str) {
    if let Some(value) = number(row, source) {
        properties.insert(target.into(), json!(value));
    }
}

fn insert_text(properties: &mut Map<String, Value>, row: &Value, source: &str, target: &str) {
    if let Some(value) = text(row.get(source)) {
        properties.insert(target.into(), json!(value));
    }
}

fn finish_properties(
    properties: &mut Map<String, Value>,
    primary_value: Option<f64>,
    primary_unit: &str,
    method: &str,
) {
    properties.insert(
        "primaryValue".into(),
        primary_value.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert("primaryUnit".into(), json!(primary_unit));
    properties.insert("keyLevels".into(), json!([
        {"name": "observed primary value", "price": primary_value, "type": "observation"},
        {"name": "zero-flow disruption floor", "price": 0.0, "type": "flow-floor"},
        {"name": "half normal-flow reference", "price": primary_value.map(|value| value / 2.0), "type": "flow-reference"},
        {"name": "observed-flow doubling reference", "price": primary_value.map(|value| value * 2.0), "type": "flow-reference"}
    ]));
    properties.insert(
        "marketStructureAnalysis".into(),
        json!({
            "alias": "MSA",
            "method": method,
            "primaryValue": primary_value,
            "primaryUnit": primary_unit
        }),
    );
}

fn add_correlation_keys(properties: &mut Map<String, Value>, extra: &[String]) {
    if let Some(keys) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut keys = keys;
        for key in extra {
            keys.push(json!(key));
        }
        keys.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
        keys.dedup();
        properties.insert("correlationKeys".into(), json!(keys));
    }
}

fn make_entity(
    id: String,
    plugin_id: &str,
    context: &SourceContext,
    timestamp: DateTime<Utc>,
    label: String,
) -> GeoEntity {
    entity_with_context(id, plugin_id, context, timestamp, label)
}

fn parse_hormuz_summary(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
) -> Vec<GeoEntity> {
    let timestamp = text(payload.get("last_poll"))
        .and_then(|value| parse_timestamp_str(&value))
        .unwrap_or_else(Utc::now);
    let oil = number(payload, "oil_export_barrels");
    let mut entity = make_entity(
        "hormuz-summary".into(),
        plugin_id,
        context,
        timestamp,
        format!(
            "Hormuz 24h oil flow {}",
            oil.map(|value| format!("{value:.0} bbl"))
                .unwrap_or_else(|| "update".into())
        ),
    );
    let mut properties = shared_correlation_properties(context);
    for key in [
        "gulf_of_oman_ships",
        "in_strait",
        "inbound",
        "outbound",
        "outbound_iran",
        "outbound_oman",
        "outbound_unidentified",
        "period_hours",
        "persian_gulf_ships",
        "total_crossings",
        "total_ships",
        "oil_export_barrels",
        "oil_export_crude_barrels",
        "oil_export_petrochem_barrels",
    ] {
        insert_number(&mut properties, payload, key, &key.replace('_', "-"));
    }
    properties.insert("newsCategory".into(), json!("maritime-chokepoint-flow"));
    properties.insert("publisher".into(), json!("Strait of Hormuz Ship Monitor"));
    finish_properties(
        &mut properties,
        oil,
        "barrels per 24h",
        "24-hour Hormuz oil-export, crossing, vessel-count, and path-distribution monitoring.",
    );
    add_correlation_keys(
        &mut properties,
        &["hormuz-oil-flow".into(), "energy-chokepoint".into()],
    );
    entity.properties = properties;
    vec![entity]
}

fn parse_bab_summary(payload: &Value, plugin_id: &str, context: &SourceContext) -> Vec<GeoEntity> {
    let timestamp = text(payload.get("last_poll"))
        .and_then(|value| parse_timestamp_str(&value))
        .unwrap_or_else(Utc::now);
    let oil = number(payload, "oil_barrels");
    let mut entity = make_entity(
        "bab-summary".into(),
        plugin_id,
        context,
        timestamp,
        format!(
            "Bab el-Mandeb 24h oil flow {}",
            oil.map(|value| format!("{value:.0} bbl"))
                .unwrap_or_else(|| "update".into())
        ),
    );
    let mut properties = shared_correlation_properties(context);
    for key in [
        "gas_tons",
        "gulf_of_aden_ships",
        "in_strait",
        "northbound",
        "southbound",
        "period_hours",
        "red_sea_ships",
        "total_crossings",
        "total_ships",
        "oil_barrels",
        "oil_north_barrels",
        "oil_south_barrels",
    ] {
        insert_number(&mut properties, payload, key, &key.replace('_', "-"));
    }
    properties.insert("newsCategory".into(), json!("maritime-chokepoint-flow"));
    properties.insert("publisher".into(), json!("Strait of Hormuz Ship Monitor"));
    finish_properties(
        &mut properties,
        oil,
        "barrels per 24h",
        "24-hour Bab el-Mandeb oil-flow, crossing, vessel-count, and Suez-route monitoring.",
    );
    add_correlation_keys(
        &mut properties,
        &[
            "bab-el-mandeb".into(),
            "suez-route".into(),
            "energy-chokepoint".into(),
        ],
    );
    entity.properties = properties;
    vec![entity]
}

fn parse_daily_rows(
    rows: &[Value],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
    kind: &str,
) -> Vec<GeoEntity> {
    rows.iter().rev().take(limit).filter_map(|row| {
        let day = text(row.get("day"))?;
        let timestamp = row_timestamp(row);
        let (id_suffix, label, primary, unit, method) = match kind {
            "hormuz-oil-daily" => {
                let total = number(row, "total_barrels");
                (day.clone(), format!("Hormuz oil exports {day}"), total, "barrels per day", "Daily Hormuz crude and petrochemical export tonnage inferred from outbound tanker movements.")
            }
            "hormuz-gas-daily" => {
                let total = number(row, "tons");
                (day.clone(), format!("Hormuz LNG/LPG exports {day}"), total, "tons per day", "Daily Hormuz LNG and LPG export tonnage inferred from outbound gas-carrier movements.")
            }
            "hormuz-dry-cargo-daily" => {
                let total = number(row, "tons");
                (day.clone(), format!("Hormuz dry cargo flow {day}"), total, "tons per day", "Daily Hormuz dry-bulk, container, and general-cargo tonnage flow.")
            }
            "bab-daily" => {
                let total = number(row, "oil_bbl");
                (day.clone(), format!("Bab el-Mandeb oil flow {day}"), total, "barrels per day", "Daily Bab el-Mandeb/Suez-route oil, gas, crossing, and vessel-count flow.")
            }
            "hormuz-sanctioned-daily" => {
                let total = number(row, "confirmed");
                (day.clone(), format!("Hormuz sanctioned-vessel sightings {day}"), total, "confirmed sightings", "Daily confirmed and possible sanctioned-vessel sightings around Hormuz.")
            }
            "fujairah-bypass-daily" => {
                let total = number(row, "barrels");
                (day.clone(), format!("Fujairah bypass exports {day}"), total, "barrels per day", "Daily Fujairah bypass-terminal export barrels and tanker-call counts.")
            }
            "fujairah-sts-daily" => {
                let total = number(row, "barrels");
                (day.clone(), format!("Fujairah STS transfer volume {day}"), total, "barrels per day", "Daily ship-to-ship transfer barrels and transfer counts around Fujairah/Khor Fakkan.")
            }
            _ => return None,
        };
        let mut entity = make_entity(format!("{kind}-{id_suffix}"), plugin_id, context, timestamp, label);
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("maritime-chokepoint-flow"));
        properties.insert("publisher".into(), json!("Strait of Hormuz Ship Monitor"));
        properties.insert("date".into(), json!(day));
        match kind {
            "hormuz-oil-daily" => {
                if let Some(crude) = row.get("crude") {
                    insert_number(&mut properties, crude, "ships", "crudeShips");
                    insert_number(&mut properties, crude, "barrels", "crudeBarrels");
                }
                if let Some(petrochem) = row.get("petrochem") {
                    insert_number(&mut properties, petrochem, "ships", "petrochemShips");
                    insert_number(&mut properties, petrochem, "barrels", "petrochemBarrels");
                }
                insert_number(&mut properties, row, "total_barrels", "totalBarrels");
            }
            "hormuz-gas-daily" => {
                insert_number(&mut properties, row, "tons", "tons");
                insert_number(&mut properties, row, "ships", "ships");
            }
            "hormuz-dry-cargo-daily" => {
                insert_number(&mut properties, row, "tons", "tons");
                insert_number(&mut properties, row, "in_tons", "inboundTons");
                insert_number(&mut properties, row, "out_tons", "outboundTons");
                insert_number(&mut properties, row, "ships", "ships");
            }
            "bab-daily" => {
                for (source, target) in [
                    ("oil_bbl", "oilBarrels"), ("oil_north_bbl", "oilNorthBarrels"), ("oil_south_bbl", "oilSouthBarrels"),
                    ("gas_tons", "gasTons"), ("northbound", "northbound"), ("southbound", "southbound"),
                    ("in_strait", "inStrait"), ("ships", "ships"),
                ] {
                    insert_number(&mut properties, row, source, target);
                }
            }
            "hormuz-sanctioned-daily" => {
                insert_number(&mut properties, row, "confirmed", "confirmedSightings");
                insert_number(&mut properties, row, "possible", "possibleSightings");
            }
            "fujairah-bypass-daily" => {
                insert_number(&mut properties, row, "barrels", "barrels");
                insert_number(&mut properties, row, "calls", "tankerCalls");
            }
            "fujairah-sts-daily" => {
                insert_number(&mut properties, row, "barrels", "barrels");
                insert_number(&mut properties, row, "transfers", "transfers");
            }
            _ => {}
        }
        finish_properties(&mut properties, primary, unit, method);
        add_correlation_keys(&mut properties, &["maritime-flow".into(), "energy-logistics".into()]);
        entity.properties = properties;
        Some(entity)
    }).collect()
}

fn parse_crossing_counts(
    rows: &[Value],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
    by_category: bool,
) -> Vec<GeoEntity> {
    rows.iter().rev().take(limit).filter_map(|row| {
        let day = text(row.get("day"))?;
        let direction = text(row.get("direction")).unwrap_or_else(|| "unknown".into());
        let category = text(row.get("ship_category"));
        let count = number(row, "count");
        let id = if by_category {
            format!("{}-{}-{}", day, direction, category.clone().unwrap_or_else(|| "unknown".into()).replace(' ', "-"))
        } else {
            format!("{day}-{direction}")
        };
        let label = if by_category {
            format!("Hormuz {} {} crossings {day}", category.clone().unwrap_or_else(|| "vessel".into()), direction)
        } else {
            format!("Hormuz {direction} crossings {day}")
        };
        let mut entity = make_entity(id, plugin_id, context, row_timestamp(row), label);
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("maritime-chokepoint-flow"));
        properties.insert("publisher".into(), json!("Strait of Hormuz Ship Monitor"));
        properties.insert("date".into(), json!(day));
        properties.insert("direction".into(), json!(direction));
        properties.insert("shipCategory".into(), category.map(Value::from).unwrap_or(Value::Null));
        properties.insert("crossingCount".into(), count.map(Value::from).unwrap_or(Value::Null));
        finish_properties(
            &mut properties,
            count,
            "vessel crossings",
            "Daily directional vessel-crossing count and ship-category mix through the Hormuz chokepoint.",
        );
        add_correlation_keys(&mut properties, &["hormuz-crossing-count".into(), format!("direction:{}", direction)]);
        entity.properties = properties;
        Some(entity)
    }).collect()
}

fn parse_sanctioned_vessels(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(matches) = payload.get("matches").and_then(Value::as_array) else {
        return vec![];
    };
    let timestamp = text(payload.get("last_refreshed"))
        .and_then(|value| parse_timestamp_str(&value))
        .unwrap_or_else(Utc::now);
    matches.iter().take(limit).filter_map(|row| {
        let name = text(row.get("ship_name"))?;
        let mmsi = text(row.get("mmsi")).unwrap_or_else(|| name.clone());
        let category = text(row.get("ship_category")).unwrap_or_else(|| "vessel".into());
        let mut entity = make_entity(
            format!("sanctioned-{mmsi}"),
            plugin_id,
            context,
            timestamp,
            format!("{name} — sanctioned {category} near Hormuz"),
        );
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("sanctions-maritime-risk"));
        properties.insert("publisher".into(), json!("Strait of Hormuz Ship Monitor / OpenSanctions"));
        for (source, target) in [
            ("mmsi", "mmsi"), ("ship_name", "shipName"), ("ship_category", "shipCategory"), ("flag", "flag"),
            ("listed_name", "listedName"), ("confidence", "confidence"), ("entity_id", "entityId"), ("source_url", "link"),
        ] {
            insert_text(&mut properties, row, source, target);
        }
        insert_number(&mut properties, row, "dwt", "deadweightTonnage");
        if let Some(value) = row.get("in_strait_now").and_then(Value::as_bool) {
            properties.insert("inStraitNow".into(), json!(value));
        }
        if let Some(programs) = row.get("programs").and_then(Value::as_array) {
            properties.insert("sanctionsPrograms".into(), json!(programs));
        }
        properties.insert("geographicMeaning".into(), json!("Vessel is anchored to the Hormuz monitoring zone because exact live coordinates are not exposed by the sanctions-match endpoint."));
        finish_properties(
            &mut properties,
            number(row, "dwt"),
            "deadweight tons",
            "Sanctioned-vessel match confidence, sanctions-program exposure, vessel class, tonnage, and current Hormuz-zone presence.",
        );
        add_correlation_keys(&mut properties, &["sanctions-risk".into(), "hormuz-vessels".into(), "ofac".into()]);
        entity.properties = properties;
        Some(entity)
    }).collect()
}

fn parse_bypass_calls(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(calls) = payload.get("calls").and_then(Value::as_array) else {
        return vec![];
    };
    calls.iter().take(limit).filter_map(|row| {
        let name = text(row.get("name"))?;
        let latitude = number(row, "lat")?;
        let longitude = number(row, "lon")?;
        let mmsi = text(row.get("mmsi")).unwrap_or_else(|| name.clone());
        let timestamp = row_timestamp(row);
        let status = text(row.get("status")).unwrap_or_else(|| "terminal-call".into());
        let mut entity = make_entity(
            format!("fujairah-call-{mmsi}"),
            plugin_id,
            context,
            timestamp,
            format!("{name} — Fujairah bypass {status}"),
        );
        entity.latitude = latitude;
        entity.longitude = longitude;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("energy-logistics-infrastructure"));
        properties.insert("publisher".into(), json!("Strait of Hormuz Ship Monitor"));
        for (source, target) in [
            ("mmsi", "mmsi"), ("name", "shipName"), ("flag", "flag"), ("destination", "destination"), ("status", "status"),
        ] {
            insert_text(&mut properties, row, source, target);
        }
        for (source, target) in [
            ("barrels", "estimatedBarrels"), ("dwt", "deadweightTonnage"), ("hours", "hoursAtTerminal"),
        ] {
            insert_number(&mut properties, row, source, target);
        }
        insert_text(&mut properties, payload, "terminal", "terminal");
        finish_properties(
            &mut properties,
            number(row, "barrels"),
            "estimated barrels",
            "Fujairah bypass terminal tanker-call analysis using exact AIS position, estimated cargo barrels, vessel tonnage, and terminal dwell time.",
        );
        add_correlation_keys(&mut properties, &["fujairah".into(), "oil-bypass".into(), "energy-logistics".into()]);
        entity.properties = properties;
        Some(entity)
    }).collect()
}

fn parse_zone_vessel_mix(
    rows: &[Value],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    rows.iter().take(limit).filter_map(|row| {
        let zone = text(row.get("zone"))?;
        let category = text(row.get("ship_category")).unwrap_or_else(|| "unknown".into());
        let count = number(row, "count");
        let mut entity = make_entity(
            format!("zone-mix-{}-{}", zone, category.replace(' ', "-")),
            plugin_id,
            context,
            Utc::now(),
            format!("Hormuz {zone} {category} vessels"),
        );
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("maritime-chokepoint-vessel-mix"));
        properties.insert("publisher".into(), json!("Strait of Hormuz Ship Monitor"));
        properties.insert("zone".into(), json!(zone));
        properties.insert("shipCategory".into(), json!(category));
        insert_number(&mut properties, row, "count", "vesselCount");
        insert_number(&mut properties, row, "total_dwt", "totalDeadweightTonnage");
        finish_properties(
            &mut properties,
            count,
            "vessels",
            "Current vessel-count and aggregate-tonnage mix by Hormuz monitoring zone and vessel class.",
        );
        add_correlation_keys(&mut properties, &["hormuz-vessel-mix".into(), format!("zone:{zone}")]);
        entity.properties = properties;
        Some(entity)
    }).collect()
}

fn parse_crossing_type_mix(
    rows: &[Value],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    rows.iter().take(limit).filter_map(|row| {
        let direction = text(row.get("direction")).unwrap_or_else(|| "unknown".into());
        let category = text(row.get("ship_category")).unwrap_or_else(|| "unknown".into());
        let count = number(row, "count");
        let mut entity = make_entity(
            format!("crossing-type-{}-{}", direction, category.replace(' ', "-")),
            plugin_id,
            context,
            Utc::now(),
            format!("Hormuz {direction} {category} crossings"),
        );
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("maritime-chokepoint-flow"));
        properties.insert("publisher".into(), json!("Strait of Hormuz Ship Monitor"));
        properties.insert("direction".into(), json!(direction));
        properties.insert("shipCategory".into(), json!(category));
        insert_number(&mut properties, row, "count", "crossingCount");
        insert_number(&mut properties, row, "total_dwt", "totalDeadweightTonnage");
        insert_number(&mut properties, row, "avg_dwt", "averageDeadweightTonnage");
        finish_properties(
            &mut properties,
            count,
            "vessel crossings",
            "24-hour directional Hormuz crossing mix by vessel class, count, aggregate tonnage, and average vessel size.",
        );
        add_correlation_keys(&mut properties, &["hormuz-crossing-mix".into(), format!("direction:{direction}")]);
        entity.properties = properties;
        Some(entity)
    }).collect()
}

fn parse_sanctions_summary(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
) -> Vec<GeoEntity> {
    let timestamp = text(payload.get("last_refreshed"))
        .and_then(|value| parse_timestamp_str(&value))
        .unwrap_or_else(Utc::now);
    let total = number(payload, "total_listed");
    let mut entity = make_entity(
        "hormuz-sanctions-summary".into(),
        plugin_id,
        context,
        timestamp,
        "Hormuz sanctions exposure summary".into(),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("sanctions-maritime-risk"));
    properties.insert(
        "publisher".into(),
        json!("Strait of Hormuz Ship Monitor / OpenSanctions"),
    );
    for key in [
        "confirmed",
        "possible",
        "confirmed_24h",
        "possible_24h",
        "confirmed_in_strait",
        "possible_in_strait",
        "period_hours",
        "total_listed",
    ] {
        insert_number(&mut properties, payload, key, &key.replace('_', "-"));
    }
    insert_text(&mut properties, payload, "source", "source");
    finish_properties(
        &mut properties,
        total,
        "listed entities",
        "Sanctions-list exposure summary using confirmed/possible vessel matches, 24-hour sightings, in-strait presence, and total listed entities.",
    );
    add_correlation_keys(
        &mut properties,
        &[
            "sanctions-risk".into(),
            "dark-fleet".into(),
            "hormuz-vessels".into(),
        ],
    );
    entity.properties = properties;
    vec![entity]
}

fn parse_sts_transfers(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(transfers) = payload
        .get("sts")
        .and_then(|sts| sts.get("transfers"))
        .and_then(Value::as_array)
    else {
        return vec![];
    };
    transfers.iter().take(limit).filter_map(|row| {
        let latitude = number(row, "lat")?;
        let longitude = number(row, "lon")?;
        let giver = text(row.get("giver")).unwrap_or_else(|| "unknown".into());
        let taker = text(row.get("taker")).unwrap_or_else(|| "unknown".into());
        let start_ts = number(row, "start_ts").unwrap_or_default() as u64;
        let small = row.get("small").cloned().unwrap_or(Value::Null);
        let big = row.get("big").cloned().unwrap_or(Value::Null);
        let small_name = text(small.get("name")).unwrap_or_else(|| "unknown vessel".into());
        let big_name = text(big.get("name")).unwrap_or_else(|| "unknown vessel".into());
        let timestamp = text(row.get("start"))
            .and_then(|value| parse_timestamp_str(&value))
            .unwrap_or_else(Utc::now);
        let mut entity = make_entity(
            format!("sts-{giver}-{taker}-{start_ts}"),
            plugin_id,
            context,
            timestamp,
            format!("{small_name} → {big_name} STS transfer"),
        );
        entity.latitude = latitude;
        entity.longitude = longitude;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("ship-to-ship-transfer-risk"));
        properties.insert("publisher".into(), json!("Strait of Hormuz Ship Monitor"));
        for (source, target) in [
            ("area", "area"), ("kind", "status"), ("start", "startTime"), ("end", "endTime"),
        ] {
            insert_text(&mut properties, row, source, target);
        }
        for (source, target) in [
            ("barrels", "estimatedBarrels"), ("counted_barrels", "countedBarrels"), ("new_barrels", "newBarrels"),
            ("hours", "transferHours"), ("closest_m", "closestApproachMeters"), ("polls", "observationPolls"),
        ] {
            insert_number(&mut properties, row, source, target);
        }
        for (prefix, vessel) in [("small", &small), ("big", &big)] {
            for (source, target) in [
                ("name", "Name"), ("mmsi", "Mmsi"), ("imo", "Imo"), ("flag", "Flag"), ("category", "Category"),
            ] {
                insert_text(&mut properties, vessel, source, &format!("{prefix}{target}"));
            }
            insert_number(&mut properties, vessel, "dwt", &format!("{prefix}Dwt"));
            if let Some(value) = vessel.get("sanctioned") {
                properties.insert(format!("{prefix}Sanctioned"), value.clone());
            }
        }
        if let Some(value) = row.get("open").and_then(Value::as_bool) {
            properties.insert("open".into(), json!(value));
        }
        if let Some(value) = row.get("counted_in").and_then(Value::as_array) {
            properties.insert("countedIn".into(), json!(value));
        }
        finish_properties(
            &mut properties,
            number(row, "barrels"),
            "estimated barrels",
            "Exact-location ship-to-ship transfer analysis using vessel pairing, transfer barrels, closest approach, duration, open status, and sanctions exposure.",
        );
        add_correlation_keys(&mut properties, &["sts-transfer".into(), "dark-fleet-risk".into(), "fujairah".into()]);
        entity.properties = properties;
        Some(entity)
    }).collect()
}

fn inventory_region_coordinates(key: &str, context: &SourceContext) -> (f64, f64, String) {
    let region = key.split('/').nth(1).unwrap_or("global");
    let (latitude, longitude) = match region {
        "us" => (38.9, -77.0),
        "eu" => (50.85, 4.35),
        "gb" => (51.5, -0.12),
        "in" => (28.61, 77.2),
        "jp" => (35.68, 139.69),
        "kr" => (37.56, 126.97),
        "sa" => (24.71, 46.68),
        _ => (context.latitude, context.longitude),
    };
    (latitude, longitude, region.into())
}

fn parse_inventory_series(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(points) = payload.get("points").and_then(Value::as_array) else {
        return vec![];
    };
    let key = text(payload.get("key")).unwrap_or_else(|| "energy-inventory".into());
    let unit = text(payload.get("unit")).unwrap_or_else(|| "units".into());
    let reversed = points.iter().rev().take(limit).collect::<Vec<_>>();
    reversed.iter().enumerate().filter_map(|(index, row)| {
        let date = text(row.get("date"))?;
        let value = number(row, "value")?;
        let timestamp = day_timestamp(&date).unwrap_or_else(Utc::now);
        let (latitude, longitude, region) = inventory_region_coordinates(&key, context);
        let mut entity = make_entity(
            format!("{}-{date}", key.replace('/', "-")),
            plugin_id,
            context,
            timestamp,
            format!("{} inventory — {date}", key),
        );
        entity.latitude = latitude;
        entity.longitude = longitude;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("energy-inventories"));
        properties.insert("publisher".into(), json!("Strait of Hormuz Ship Monitor inventory aggregation"));
        properties.insert("inventoryKey".into(), json!(key));
        properties.insert("region".into(), json!(region));
        properties.insert("unit".into(), json!(unit));
        properties.insert("date".into(), json!(date));
        properties.insert("value".into(), json!(value));
        if let Some(previous) = reversed.get(index + 1).and_then(|row| number(row, "value")) {
            properties.insert("previousValue".into(), json!(previous));
            properties.insert("change".into(), json!(value - previous));
            if previous != 0.0 {
                properties.insert("changePercent".into(), json!((value - previous) / previous * 100.0));
            }
        }
        if let Some(prelim) = row.get("prelim").and_then(Value::as_bool) {
            properties.insert("preliminary".into(), json!(prelim));
        }
        finish_properties(
            &mut properties,
            Some(value),
            &unit,
            "Energy-inventory time-series level, sequential change, percent change, regional scarcity, and commodity-market correlation.",
        );
        add_correlation_keys(&mut properties, &["energy-inventories".into(), format!("inventory-key:{key}")]);
        entity.properties = properties;
        Some(entity)
    }).collect()
}

fn parse_inventory_summary(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(series_rows) = payload.get("series").and_then(Value::as_array) else {
        return vec![];
    };
    let timestamp = text(payload.get("generated_at"))
        .and_then(|value| parse_timestamp_str(&value))
        .unwrap_or_else(Utc::now);
    series_rows.iter().take(limit).filter_map(|row| {
        let key = text(row.get("key"))?;
        let region = text(row.get("region")).unwrap_or_else(|| "global".into());
        let series = text(row.get("series")).unwrap_or_else(|| key.clone());
        let unit = text(row.get("unit")).unwrap_or_else(|| "units".into());
        let latest = row.get("latest")?;
        let previous = row.get("previous");
        let value = number(latest, "value")?;
        let previous_value = previous.and_then(|row| number(row, "value"));
        let date = text(latest.get("date")).unwrap_or_default();
        let mut entity = make_entity(
            key.replace('/', "-"),
            plugin_id,
            context,
            timestamp,
            format!("{} {} inventory — {}", region.to_uppercase(), series, date),
        );
        let (latitude, longitude) = match region.as_str() {
            "us" => (38.9, -77.0),
            "eu" => (50.85, 4.35),
            "gb" => (51.5, -0.12),
            "in" => (28.61, 77.2),
            "jp" => (35.68, 139.69),
            "kr" => (37.56, 126.97),
            "sa" => (24.71, 46.68),
            _ => (context.latitude, context.longitude),
        };
        entity.latitude = latitude;
        entity.longitude = longitude;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("energy-inventories"));
        properties.insert("publisher".into(), json!("Strait of Hormuz Ship Monitor inventory aggregation"));
        properties.insert("inventoryKey".into(), json!(key));
        properties.insert("region".into(), json!(region));
        properties.insert("series".into(), json!(series));
        properties.insert("unit".into(), json!(unit));
        properties.insert("date".into(), json!(date));
        properties.insert("value".into(), json!(value));
        properties.insert("previousValue".into(), previous_value.map(Value::from).unwrap_or(Value::Null));
        if let Some(previous_value) = previous_value {
            let change = value - previous_value;
            properties.insert("change".into(), json!(change));
            if previous_value != 0.0 {
                properties.insert("changePercent".into(), json!(change / previous_value * 100.0));
            }
        }
        insert_number(&mut properties, row, "points", "historyPoints");
        finish_properties(
            &mut properties,
            Some(value),
            &unit,
            "Regional energy-inventory level, week/month change, and cross-region availability comparison.",
        );
        add_correlation_keys(&mut properties, &["energy-inventories".into(), format!("inventory-region:{region}")]);
        entity.properties = properties;
        Some(entity)
    }).collect()
}

fn decode_incident_value<'a>(
    strings: &'a [Value],
    row: &'a [Value],
    index: usize,
    keyed: &HashSet<usize>,
) -> Value {
    let Some(value) = row.get(index) else {
        return Value::Null;
    };
    if keyed.contains(&index) {
        if let Some(position) = value.as_u64() {
            return strings
                .get(position as usize)
                .cloned()
                .unwrap_or(Value::Null);
        }
    }
    value.clone()
}

fn parse_ukmto_incidents(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(table) = payload.get("t") else {
        return vec![];
    };
    let Some(columns) = table.get("c").and_then(Value::as_array) else {
        return vec![];
    };
    let Some(rows) = table.get("r").and_then(Value::as_array) else {
        return vec![];
    };
    let strings = payload
        .get("s")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let keyed = table
        .get("k")
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_u64)
                .map(|value| value as usize)
                .collect::<HashSet<_>>()
        })
        .unwrap_or_default();
    rows.iter().take(limit).filter_map(|row_value| {
        let row = row_value.as_array()?;
        let mut record = Map::new();
        for (index, column) in columns.iter().enumerate() {
            if let Some(name) = column.as_str() {
                record.insert(name.into(), decode_incident_value(&strings, row, index, &keyed));
            }
        }
        let incident = Value::Object(record);
        let latitude = number(&incident, "lat")?;
        let longitude = number(&incident, "lon")?;
        let incident_id = text(incident.get("id"))?;
        let incident_type = text(incident.get("type")).unwrap_or_else(|| "incident".into());
        let place = text(incident.get("place")).unwrap_or_else(|| "maritime area".into());
        let timestamp = number(&incident, "ts")
            .and_then(|value| DateTime::from_timestamp(value as i64, 0))
            .unwrap_or_else(Utc::now);
        let mut entity = make_entity(
            format!("ukmto-{incident_id}"),
            plugin_id,
            context,
            timestamp,
            format!("UKMTO {incident_type} — {place}"),
        );
        entity.latitude = latitude;
        entity.longitude = longitude;
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("maritime-security-incident"));
        properties.insert("publisher".into(), json!("UKMTO"));
        for (source, target) in [
            ("id", "incidentId"), ("type", "incidentType"), ("vessel_type", "vesselType"), ("place", "place"), ("text", "summary"),
        ] {
            insert_text(&mut properties, &incident, source, target);
        }
        for flag in ["fire", "sunk", "abandoned", "casualty", "time_late"] {
            if let Some(value) = number(&incident, flag) {
                properties.insert(flag.replace('_', "-"), json!(value != 0.0));
            }
        }
        properties.insert("license".into(), json!("UKMTO, Crown copyright, Open Government Licence v3.0"));
        properties.insert("isEventLocation".into(), json!(true));
        finish_properties(
            &mut properties,
            number(&incident, "casualty"),
            "casualty flag",
            "Exact-location UKMTO maritime-security incident severity using incident type, fire/sinking/abandonment/casualty flags, vessel type, and chokepoint proximity.",
        );
        add_correlation_keys(&mut properties, &["ukmto".into(), "maritime-security".into(), format!("incident-type:{}", incident_type.to_ascii_lowercase().replace(' ', "-"))]);
        entity.properties = properties;
        Some(entity)
    }).collect()
}

fn parse_bab_crossings(
    rows: &[Value],
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    rows.iter().take(limit).filter_map(|row| {
        let crossing_id = number(row, "crossing_id")? as u64;
        let ship_name = text(row.get("ship_name")).unwrap_or_else(|| "Unknown vessel".into());
        let direction = text(row.get("direction")).unwrap_or_else(|| "unknown".into());
        let timestamp = row_timestamp(row);
        let mut entity = make_entity(
            format!("bab-crossing-{crossing_id}"),
            plugin_id,
            context,
            timestamp,
            format!("{ship_name} — {direction} Bab el-Mandeb transit"),
        );
        let (latitude, longitude, side) = match direction.as_str() {
            "northbound" => (12.95, 43.05, "Red Sea side"),
            "southbound" => (12.25, 43.95, "Gulf of Aden side"),
            _ => (12.58, 43.33, "central chokepoint"),
        };
        entity.latitude = latitude;
        entity.longitude = longitude;
        let category = text(row.get("ship_category")).unwrap_or_else(|| "unknown".into());
        let mut properties = shared_correlation_properties(context);
        properties.insert("newsCategory".into(), json!("maritime-chokepoint-transit"));
        properties.insert("publisher".into(), json!("Strait of Hormuz Ship Monitor"));
        for (source, target) in [
            ("ship_name", "shipName"), ("mmsi", "mmsi"), ("direction", "direction"), ("first_seen_zone", "firstSeenZone"),
            ("last_seen_zone", "lastSeenZone"), ("flag", "flag"), ("destination", "destination"), ("ship_category", "shipCategory"),
        ] {
            insert_text(&mut properties, row, source, target);
        }
        for (source, target) in [("gap_hours", "gapHours"), ("dwt", "deadweightTonnage"), ("length", "vesselLengthMeters")] {
            insert_number(&mut properties, row, source, target);
        }
        properties.insert("crossingId".into(), json!(crossing_id));
        properties.insert("geographicMeaning".into(), json!(format!("Approximate {side} anchor inferred from crossing direction and zone sequence; this is a transit event, not a live AIS position.")));
        finish_properties(
            &mut properties,
            number(row, "dwt"),
            "deadweight tons",
            "Directional Bab el-Mandeb transit event analysis using zone sequence, crossing gap, vessel class, tonnage, destination, and Suez-route disruption correlations.",
        );
        add_correlation_keys(&mut properties, &["bab-el-mandeb".into(), "suez-route".into(), format!("direction:{direction}")]);
        entity.properties = properties;
        Some(entity)
    }).collect()
}

pub fn parse_maritime_chokepoint(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    dataset_kind: &str,
    limit: usize,
) -> Vec<GeoEntity> {
    match dataset_kind {
        "hormuz-summary" => parse_hormuz_summary(payload, plugin_id, context),
        "bab-summary" => parse_bab_summary(payload, plugin_id, context),
        "hormuz-oil-daily" => payload
            .get("days")
            .and_then(Value::as_array)
            .map(|rows| parse_daily_rows(rows, plugin_id, context, limit, dataset_kind))
            .unwrap_or_default(),
        "hormuz-gas-daily" => payload
            .get("days")
            .and_then(Value::as_array)
            .map(|rows| parse_daily_rows(rows, plugin_id, context, limit, dataset_kind))
            .unwrap_or_default(),
        "hormuz-dry-cargo-daily" => payload
            .get("days")
            .and_then(Value::as_array)
            .map(|rows| parse_daily_rows(rows, plugin_id, context, limit, dataset_kind))
            .unwrap_or_default(),
        "hormuz-sanctioned-daily" => payload
            .get("days")
            .and_then(Value::as_array)
            .map(|rows| parse_daily_rows(rows, plugin_id, context, limit, dataset_kind))
            .unwrap_or_default(),
        "bab-daily" => payload
            .get("days")
            .and_then(Value::as_array)
            .map(|rows| parse_daily_rows(rows, plugin_id, context, limit, dataset_kind))
            .unwrap_or_default(),
        "hormuz-crossing-daily" => payload
            .as_array()
            .map(|rows| parse_crossing_counts(rows, plugin_id, context, limit, false))
            .unwrap_or_default(),
        "hormuz-crossing-category-daily" => payload
            .as_array()
            .map(|rows| parse_crossing_counts(rows, plugin_id, context, limit, true))
            .unwrap_or_default(),
        "hormuz-sanctioned-vessels" => parse_sanctioned_vessels(payload, plugin_id, context, limit),
        "fujairah-bypass-calls" => parse_bypass_calls(payload, plugin_id, context, limit),
        "energy-inventory-summary" => parse_inventory_summary(payload, plugin_id, context, limit),
        "ukmto-incidents" => parse_ukmto_incidents(payload, plugin_id, context, limit),
        "fujairah-bypass-daily" => payload
            .get("days")
            .and_then(Value::as_array)
            .map(|rows| parse_daily_rows(rows, plugin_id, context, limit, dataset_kind))
            .unwrap_or_default(),
        "fujairah-sts-daily" => payload
            .get("sts")
            .and_then(|sts| sts.get("days"))
            .and_then(Value::as_array)
            .map(|rows| parse_daily_rows(rows, plugin_id, context, limit, dataset_kind))
            .unwrap_or_default(),
        "hormuz-zone-vessel-mix" => payload
            .as_array()
            .map(|rows| parse_zone_vessel_mix(rows, plugin_id, context, limit))
            .unwrap_or_default(),
        "hormuz-crossing-type-mix" => payload
            .as_array()
            .map(|rows| parse_crossing_type_mix(rows, plugin_id, context, limit))
            .unwrap_or_default(),
        "hormuz-sanctions-summary" => parse_sanctions_summary(payload, plugin_id, context),
        "fujairah-sts-transfers" => parse_sts_transfers(payload, plugin_id, context, limit),
        "energy-inventory-series" => parse_inventory_series(payload, plugin_id, context, limit),
        "bab-crossings" => payload
            .as_array()
            .map(|rows| parse_bab_crossings(rows, plugin_id, context, limit))
            .unwrap_or_default(),
        _ => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context() -> SourceContext {
        SourceContext {
            latitude: 26.566,
            longitude: 56.25,
            anchor_label: "Strait of Hormuz".into(),
            theme: "maritime-chokepoints".into(),
            asset_class: "energy-logistics".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_oil_daily_rows() {
        let payload = json!({"days":[{"day":"2026-11-28","crude":{"ships":1,"barrels":1000},"petrochem":{"ships":2,"barrels":500},"total_barrels":1500}]});
        let rows =
            parse_maritime_chokepoint(&payload, "earth.test", &context(), "hormuz-oil-daily", 10);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].properties["totalBarrels"], json!(1500.0));
    }

    #[test]
    fn parses_bypass_call_position() {
        let payload = json!({"calls":[{"name":"MESDAR","mmsi":"754161","lat":25.2286,"lon":56.3935,"barrels":2199087,"status":"loading","arrived":"2026-11-28T21:31:20+00:00"}]});
        let rows = parse_maritime_chokepoint(
            &payload,
            "earth.test",
            &context(),
            "fujairah-bypass-calls",
            10,
        );
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].latitude, 25.2286);
        assert_eq!(rows[0].properties["estimatedBarrels"], json!(2199087.0));
    }
}
