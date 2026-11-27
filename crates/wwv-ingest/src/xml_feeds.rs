use crate::support::{as_string, parse_timestamp, parse_timestamp_str, valid_coordinates};
use chrono::Utc;
use serde_json::{Map, Value};
use wwv_core::GeoEntity;

fn decode_xml(raw: &str) -> String {
    raw.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .trim()
        .to_owned()
}

fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!("{name}=\"");
    let start = tag.find(&needle)? + needle.len();
    let rest = &tag[start..];
    let end = rest.find('"')?;
    Some(&rest[..end])
}

fn tag_value(xml: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}");
    let start = xml.find(&open)?;
    let content_start = xml[start..].find('>')? + start + 1;
    let close = format!("</{tag}>");
    let end = xml[content_start..].find(&close)? + content_start;
    Some(decode_xml(&xml[content_start..end]))
}

fn empty_to_none(value: Option<String>) -> Option<String> {
    value.filter(|value| !value.trim().is_empty())
}

fn insert_string(properties: &mut Map<String, Value>, key: &str, value: Option<String>) {
    if let Some(value) = empty_to_none(value) {
        properties.insert(key.into(), Value::String(value));
    }
}

pub fn parse_ndbc_stations(xml: &str, plugin_id: &str, limit: usize) -> Vec<GeoEntity> {
    xml.split("<station ")
        .skip(1)
        .take(limit)
        .filter_map(|chunk| {
            let tag = chunk.split_once('>').map(|(head, _)| head).unwrap_or(chunk);
            let id = attr(tag, "id")?;
            let latitude = attr(tag, "lat")?.parse::<f64>().ok()?;
            let longitude = attr(tag, "lon")?.parse::<f64>().ok()?;
            if !valid_coordinates(latitude, longitude) {
                return None;
            }
            let mut entity = GeoEntity::new(
                format!("{plugin_id}-{id}"),
                plugin_id,
                latitude,
                longitude,
                Utc::now(),
            );
            entity.altitude = attr(tag, "elev").and_then(|value| value.parse::<f64>().ok());
            entity.label = attr(tag, "name").map(decode_xml);
            let mut properties = Map::new();
            for key in [
                "owner",
                "pgm",
                "type",
                "met",
                "currents",
                "waterquality",
                "dart",
            ] {
                if let Some(value) = attr(tag, key) {
                    properties.insert(key.into(), Value::String(decode_xml(value)));
                }
            }
            entity.properties = properties;
            Some(entity)
        })
        .collect()
}

pub fn parse_gdacs_rss(xml: &str, plugin_id: &str, limit: usize) -> Vec<GeoEntity> {
    xml.split("<item>")
        .skip(1)
        .take(limit)
        .filter_map(|item| {
            let item = item
                .split_once("</item>")
                .map(|(head, _)| head)
                .unwrap_or(item);
            let latitude = tag_value(item, "geo:lat")?.parse::<f64>().ok()?;
            let longitude = tag_value(item, "geo:long")?.parse::<f64>().ok()?;
            if !valid_coordinates(latitude, longitude) {
                return None;
            }
            let guid = tag_value(item, "guid").unwrap_or_else(|| format!("{latitude},{longitude}"));
            let timestamp = tag_value(item, "gdacs:fromdate")
                .or_else(|| tag_value(item, "pubDate"))
                .and_then(|value| parse_timestamp_str(&value))
                .unwrap_or_else(Utc::now);
            let mut entity = GeoEntity::new(
                format!("{plugin_id}-{guid}"),
                plugin_id,
                latitude,
                longitude,
                timestamp,
            );
            entity.label = tag_value(item, "title");
            let mut properties = Map::new();
            for (key, tag) in [
                ("description", "description"),
                ("link", "link"),
                ("published", "pubDate"),
                ("event_type", "gdacs:eventtype"),
                ("event_id", "gdacs:eventid"),
                ("episode_id", "gdacs:episodeid"),
                ("alert_level", "gdacs:alertlevel"),
                ("alert_score", "gdacs:alertscore"),
                ("severity", "gdacs:severity"),
                ("country", "gdacs:country"),
                ("iso3", "gdacs:iso3"),
                ("from_date", "gdacs:fromdate"),
                ("to_date", "gdacs:todate"),
                ("is_current", "gdacs:iscurrent"),
                ("cap", "gdacs:cap"),
                ("icon", "gdacs:icon"),
            ] {
                insert_string(&mut properties, key, tag_value(item, tag));
            }
            entity.properties = properties;
            Some(entity)
        })
        .collect()
}

pub fn parse_georss(xml: &str, plugin_id: &str, limit: usize) -> Vec<GeoEntity> {
    xml.split("<item")
        .skip(1)
        .take(limit)
        .filter_map(|chunk| {
            let item = chunk
                .split_once("</item>")
                .map(|(head, _)| head)
                .unwrap_or(chunk);
            let point = tag_value(item, "georss:point")?;
            let mut parts = point.split_whitespace();
            let latitude = parts.next()?.parse::<f64>().ok()?;
            let longitude = parts.next()?.parse::<f64>().ok()?;
            if !valid_coordinates(latitude, longitude) {
                return None;
            }
            let guid = tag_value(item, "guid")
                .or_else(|| tag_value(item, "id"))
                .unwrap_or_else(|| format!("{latitude},{longitude}"));
            let timestamp = tag_value(item, "pubDate")
                .or_else(|| tag_value(item, "updated"))
                .or_else(|| tag_value(item, "dc:date"))
                .and_then(|value| parse_timestamp_str(&value))
                .unwrap_or_else(Utc::now);
            let mut entity = GeoEntity::new(
                format!("{plugin_id}-{guid}"),
                plugin_id,
                latitude,
                longitude,
                timestamp,
            );
            entity.label = tag_value(item, "title");
            let mut properties = Map::new();
            for (key, tag) in [
                ("description", "description"),
                ("summary", "summary"),
                ("link", "link"),
                ("published", "pubDate"),
                ("category", "category"),
            ] {
                insert_string(&mut properties, key, tag_value(item, tag));
            }
            entity.properties = properties;
            Some(entity)
        })
        .collect()
}

fn first_kml_coordinate(raw: &str) -> Option<(f64, f64, Option<f64>)> {
    let first = raw.split_whitespace().next()?;
    let mut parts = first.split(',');
    let longitude = parts.next()?.parse::<f64>().ok()?;
    let latitude = parts.next()?.parse::<f64>().ok()?;
    let altitude = parts.next().and_then(|value| value.parse::<f64>().ok());
    valid_coordinates(latitude, longitude).then_some((latitude, longitude, altitude))
}

pub fn parse_kml(xml: &str, plugin_id: &str, limit: usize) -> Vec<GeoEntity> {
    let normalized = xml.replace("<kml:", "<").replace("</kml:", "</");
    normalized
        .split("<Placemark")
        .skip(1)
        .take(limit)
        .filter_map(|chunk| {
            let item = chunk
                .split_once("</Placemark>")
                .map(|(head, _)| head)
                .unwrap_or(chunk);
            let opening_tag = chunk.split_once('>').map(|(head, _)| head).unwrap_or(chunk);
            let coordinates = tag_value(item, "coordinates")?;
            let (latitude, longitude, altitude) = first_kml_coordinate(&coordinates)?;
            let name = tag_value(item, "name");
            let id = attr(opening_tag, "id")
                .map(decode_xml)
                .or_else(|| name.clone())
                .unwrap_or_else(|| format!("{latitude},{longitude}"));
            let timestamp = tag_value(item, "when")
                .and_then(|value| parse_timestamp_str(&value))
                .unwrap_or_else(Utc::now);
            let mut entity = GeoEntity::new(
                format!("{plugin_id}-{id}"),
                plugin_id,
                latitude,
                longitude,
                timestamp,
            );
            entity.altitude = altitude;
            entity.label = name;
            let mut properties = Map::new();
            for (key, tag) in [
                ("description", "description"),
                ("style_url", "styleUrl"),
                ("address", "address"),
                ("phone_number", "phoneNumber"),
            ] {
                insert_string(&mut properties, key, tag_value(item, tag));
            }
            for data in item.split("<Data ").skip(1).take(30) {
                let data_tag = data.split_once('>').map(|(head, _)| head).unwrap_or(data);
                if let Some(name) = attr(data_tag, "name").map(decode_xml) {
                    insert_string(
                        &mut properties,
                        &format!("data.{name}"),
                        tag_value(data, "value"),
                    );
                }
            }
            let geometry_type = if item.contains("<Polygon") {
                "Polygon"
            } else if item.contains("<LineString") {
                "LineString"
            } else if item.contains("<MultiGeometry") {
                "MultiGeometry"
            } else {
                "Point"
            };
            properties.insert("geometryType".into(), Value::String(geometry_type.into()));
            entity.properties = properties;
            Some(entity)
        })
        .collect()
}

pub fn parse_unesco_world_heritage(xml: &str, plugin_id: &str, limit: usize) -> Vec<GeoEntity> {
    xml.split("<row>")
        .skip(1)
        .take(limit)
        .filter_map(|row| {
            let row = row
                .split_once("</row>")
                .map(|(head, _)| head)
                .unwrap_or(row);
            let poi = row.split_once("<poi>").map(|(_, tail)| tail)?;
            let latitude = tag_value(poi, "latitude")?.parse::<f64>().ok()?;
            let longitude = tag_value(poi, "longitude")?.parse::<f64>().ok()?;
            if !valid_coordinates(latitude, longitude) {
                return None;
            }
            let id = tag_value(row, "unique_number")
                .or_else(|| tag_value(row, "id_number"))
                .unwrap_or_else(|| format!("{latitude},{longitude}"));
            let mut entity = GeoEntity::new(
                format!("{plugin_id}-{id}"),
                plugin_id,
                latitude,
                longitude,
                Utc::now(),
            );
            entity.label = tag_value(row, "site");
            let mut properties = Map::new();
            for (key, tag) in [
                ("id_number", "id_number"),
                ("http_url", "http_url"),
                ("image_url", "image_url"),
                ("iso_code", "iso_code"),
                ("regions", "regions"),
                ("category", "category"),
                ("criteria", "criteria_txt"),
                ("date_inscribed", "date_inscribed"),
                ("secondary_dates", "secondary_dates"),
                ("short_description", "short_description"),
                ("states", "states"),
                ("transnational", "transnational"),
                ("danger", "danger"),
            ] {
                insert_string(&mut properties, key, tag_value(row, tag));
            }
            entity.properties = properties;
            Some(entity)
        })
        .collect()
}

fn numeric_values(raw: &str) -> Vec<f64> {
    raw.split(|character: char| character.is_whitespace() || character == ',')
        .filter_map(|part| part.parse::<f64>().ok())
        .collect()
}

fn gml_coordinate(feature: roxmltree::Node<'_, '_>) -> Option<(f64, f64)> {
    for node in feature.descendants().filter(|node| node.is_element()) {
        let name = node.tag_name().name();
        if name != "pos" && name != "coordinates" {
            continue;
        }
        let text = node.text()?.trim();
        let values = numeric_values(text);
        if values.len() < 2 {
            continue;
        }
        // GML 3 `pos` follows EPSG:4326 axis order (latitude, longitude),
        // while older GML 2 `coordinates` tuples are longitude,latitude.
        let (latitude, longitude) = if name == "pos" {
            (values[0], values[1])
        } else {
            (values[1], values[0])
        };
        if valid_coordinates(latitude, longitude) {
            return Some((latitude, longitude));
        }
    }
    None
}

pub fn parse_gml_features(xml: &str, plugin_id: &str, limit: usize) -> Vec<GeoEntity> {
    let Ok(document) = roxmltree::Document::parse(xml) else {
        return vec![];
    };
    let mut entities = Vec::new();
    for member in document.descendants().filter(|node| {
        node.is_element() && matches!(node.tag_name().name(), "member" | "featureMember")
    }) {
        for feature in member
            .children()
            .filter(|node| node.is_element() && node.tag_name().name() != "boundedBy")
        {
            if entities.len() >= limit {
                return entities;
            }
            let Some((latitude, longitude)) = gml_coordinate(feature) else {
                continue;
            };
            let mut properties = Map::new();
            for node in feature.descendants().filter(|node| node.is_element()) {
                if node == feature || node.children().any(|child| child.is_element()) {
                    continue;
                }
                let key = node.tag_name().name();
                if matches!(
                    key,
                    "pos" | "coordinates" | "lowerCorner" | "upperCorner" | "boundedBy"
                ) {
                    continue;
                }
                let Some(value) = node.text().map(str::trim).filter(|value| !value.is_empty())
                else {
                    continue;
                };
                properties
                    .entry(key.to_owned())
                    .or_insert_with(|| Value::String(value.to_owned()));
            }
            let id = feature
                .attributes()
                .find(|attribute| attribute.name() == "id")
                .map(|attribute| attribute.value().to_owned())
                .or_else(|| as_string(properties.get("id")))
                .or_else(|| as_string(properties.get("dep_id")))
                .or_else(|| as_string(properties.get("objectid")))
                .unwrap_or_else(|| entities.len().to_string());
            let timestamp = [
                "timestampExternal",
                "timestamp",
                "entry_timestamp",
                "timeStamp",
                "updated",
            ]
            .iter()
            .find_map(|key| properties.get(*key))
            .map(Some)
            .unwrap_or(None);
            let mut entity = GeoEntity::new(
                format!("{plugin_id}-{id}"),
                plugin_id,
                latitude,
                longitude,
                parse_timestamp(timestamp),
            );
            entity.label = as_string(properties.get("name"))
                .or_else(|| as_string(properties.get("site_name")))
                .or_else(|| as_string(properties.get("title")))
                .or_else(|| as_string(properties.get("id")));
            entity.properties = properties;
            entities.push(entity);
        }
    }
    entities
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ndbc_station_attributes() {
        let xml = r#"<stations><station id="13001" lat="12" lon="-23" elev="0" name="NE Extension" owner="Test" type="buoy"/></stations>"#;
        let entities = parse_ndbc_stations(xml, "test.ndbc", 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].latitude, 12.0);
        assert_eq!(entities[0].longitude, -23.0);
        assert_eq!(entities[0].label.as_deref(), Some("NE Extension"));
    }

    #[test]
    fn parses_gdacs_namespaced_point() {
        let xml = r#"<rss><channel><item><title>Green earthquake</title><guid>EQ1</guid><pubDate>Wed, 25 Nov 2026 01:52:01 GMT</pubDate><geo:lat>-63.1</geo:lat><geo:long>170.9</geo:long><gdacs:eventtype>EQ</gdacs:eventtype></item></channel></rss>"#;
        let entities = parse_gdacs_rss(xml, "test.gdacs", 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].latitude, -63.1);
        assert_eq!(entities[0].longitude, 170.9);
    }

    #[test]
    fn parses_georss_point_items() {
        let xml = r#"<rss><channel><item><title>Bulusan</title><guid>V1</guid><pubDate>Wed, 25 Nov 2026 01:52:01 GMT</pubDate><georss:point>12.769 124.056</georss:point><description>Volcanic unrest</description></item></channel></rss>"#;
        let entities = parse_georss(xml, "test.georss", 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].latitude, 12.769);
        assert_eq!(entities[0].longitude, 124.056);
        assert_eq!(entities[0].label.as_deref(), Some("Bulusan"));
    }

    #[test]
    fn parses_kml_placemark_coordinates() {
        let xml = r#"<kml><Document><Placemark id="p1"><name>Test Site</name><description>Example</description><TimeStamp><when>2026-11-26T00:00:00Z</when></TimeStamp><ExtendedData><Data name="category"><value>water</value></Data></ExtendedData><Point><coordinates>124.056,12.769,35</coordinates></Point></Placemark></Document></kml>"#;
        let entities = parse_kml(xml, "test.kml", 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].latitude, 12.769);
        assert_eq!(entities[0].longitude, 124.056);
        assert_eq!(entities[0].altitude, Some(35.0));
        assert_eq!(entities[0].label.as_deref(), Some("Test Site"));
        assert_eq!(
            entities[0].properties.get("data.category"),
            Some(&Value::String("water".into()))
        );
    }

    #[test]
    fn parses_gml_feature_members() {
        let xml = r#"<wfs:FeatureCollection xmlns:wfs="http://www.opengis.net/wfs/2.0" xmlns:gml="http://www.opengis.net/gml" xmlns:ms="x"><wfs:member><ms:mrds-high gml:id="mrds-high.1"><ms:geometry><gml:Point><gml:pos>-26.3 -70.3</gml:pos></gml:Point></ms:geometry><ms:dep_id>1</ms:dep_id><ms:site_name>Estaca</ms:site_name><ms:dev_stat>Past Producer</ms:dev_stat></ms:mrds-high></wfs:member></wfs:FeatureCollection>"#;
        let entities = parse_gml_features(xml, "test.gml", 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].latitude, -26.3);
        assert_eq!(entities[0].longitude, -70.3);
        assert_eq!(entities[0].label.as_deref(), Some("Estaca"));
    }

    #[test]
    fn parses_unesco_first_poi() {
        let xml = r#"<query><row><id_number>1133</id_number><unique_number>2513</unique_number><geolocations><poi><latitude>38.1</latitude><longitude>15.9</longitude></poi></geolocations><site>Beech Forests</site></row></query>"#;
        let entities = parse_unesco_world_heritage(xml, "test.unesco", 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].label.as_deref(), Some("Beech Forests"));
    }
}
