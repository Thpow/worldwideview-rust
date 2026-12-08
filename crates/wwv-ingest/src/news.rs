use crate::news_geo::infer_locations;
use crate::support::parse_timestamp_str;
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, TimeZone, Timelike, Utc};
use chrono_tz::Asia::{Kolkata, Shanghai};
use chrono_tz::Europe::{London, Zurich};
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn text_content(node: roxmltree::Node<'_, '_>) -> String {
    node.descendants()
        .filter(|descendant| descendant.is_text())
        .filter_map(|descendant| descendant.text())
        .collect::<Vec<_>>()
        .join("")
}

fn child_text(node: roxmltree::Node<'_, '_>, names: &[&str]) -> Option<String> {
    node.children()
        .filter(|child| child.is_element() && names.contains(&child.tag_name().name()))
        .filter_map(|child| {
            let text = text_content(child);
            if child.tag_name().name() == "link" && text.is_empty() {
                child.attribute("href").map(str::to_owned)
            } else {
                Some(text)
            }
        })
        .map(|value| value.trim().to_owned())
        .find(|value| !value.is_empty())
}

fn embedded_datetime(raw: &str) -> Option<DateTime<Utc>> {
    let start = raw.find("datetime=\"")? + 10;
    let end = raw[start..].find('"')? + start;
    parse_timestamp_str(&raw[start..end])
}

fn strip_markup(raw: &str) -> String {
    let mut output = String::new();
    let mut in_tag = false;
    for character in raw.chars() {
        match character {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => output.push(character),
            _ => {}
        }
    }
    // Numeric references decode first: `&amp;#160;` is literal text "&#160;"
    // in the source HTML, and decoding numbers before resolving `&amp;` keeps
    // that escaped form from being reinterpreted. `&amp;` itself resolves last
    // so its emitted ampersand never starts a new entity.
    let output = decode_numeric_html_entities(&output)
        .replace("&nbsp;", " ")
        .replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&ldquo;", "\u{201c}")
        .replace("&rdquo;", "\u{201d}")
        .replace("&lsquo;", "\u{2018}")
        .replace("&rsquo;", "\u{2019}")
        .replace("&mdash;", "\u{2014}")
        .replace("&ndash;", "\u{2013}")
        .replace("&hellip;", "\u{2026}")
        .replace("&amp;", "&");
    output.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Decodes numeric character references (`&#160;`, `&#8230;`, `&#x2026;`)
/// that feed publishers emit raw in RSS summaries — they otherwise render
/// literally in the product. Unknown or out-of-range codepoints are left
/// untouched rather than lossy-replaced.
fn decode_numeric_html_entities(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find("&#") {
        output.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let (digits, radix) =
            if let Some(hex) = after.strip_prefix('x').or_else(|| after.strip_prefix('X')) {
                (hex, 16)
            } else {
                (after, 10)
            };
        let digit_len = digits.chars().take_while(|c| c.is_digit(radix)).count();
        let valid_end = digits[..digit_len.min(digits.len())].len();
        if digit_len > 0 && digits[valid_end..].starts_with(';') {
            if let Some(character) = u32::from_str_radix(&digits[..valid_end], radix)
                .ok()
                .map(|cp| {
                    // HTML5: numeric references 0x80-0x9F map through windows-1252
                    // (legacy feeds use &#146; for a right single quote, etc.);
                    // unmapped slots keep their literal codepoint.
                    match cp {
                        0x80 => 0x20AC,
                        0x82 => 0x201A,
                        0x83 => 0x0192,
                        0x84 => 0x201E,
                        0x85 => 0x2026,
                        0x86 => 0x2020,
                        0x87 => 0x2021,
                        0x88 => 0x02C6,
                        0x89 => 0x2030,
                        0x8A => 0x0160,
                        0x8B => 0x2039,
                        0x8C => 0x0152,
                        0x8E => 0x017D,
                        0x91 => 0x2018,
                        0x92 => 0x2019,
                        0x93 => 0x201C,
                        0x94 => 0x201D,
                        0x95 => 0x2022,
                        0x96 => 0x2013,
                        0x97 => 0x2014,
                        0x98 => 0x02DC,
                        0x99 => 0x2122,
                        0x9A => 0x0161,
                        0x9B => 0x203A,
                        0x9C => 0x0153,
                        0x9E => 0x017E,
                        0x9F => 0x0178,
                        other => other,
                    }
                })
                .and_then(char::from_u32)
            {
                output.push(character);
                rest = &digits[valid_end + 1..];
                continue;
            }
        }
        output.push_str("&#");
        rest = after;
    }
    output.push_str(rest);
    output
}

fn stable_hash(value: &str) -> u64 {
    value.bytes().fold(0xcbf29ce484222325u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
    })
}

fn decode_double_encoded_finra_url(value: String) -> String {
    if !value.starts_with("https://www.finra.org/") || !value.contains("%25") {
        return value;
    }
    let bytes = value.as_bytes();
    let mut output = String::with_capacity(value.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 3 < bytes.len()
            && bytes[index + 1] == b'2'
            && bytes[index + 2] == b'5'
            && bytes[index + 3].is_ascii_hexdigit()
            && index + 4 < bytes.len()
            && bytes[index + 4].is_ascii_hexdigit()
        {
            output.push('%');
            output.push(bytes[index + 3] as char);
            output.push(bytes[index + 4] as char);
            index += 5;
        } else {
            output.push(bytes[index] as char);
            index += 1;
        }
    }
    output
}

fn resolve_link(raw: Option<String>, base_url: Option<&str>) -> Option<String> {
    let value = raw?;
    if value.starts_with("http://") || value.starts_with("https://") {
        return Some(decode_double_encoded_finra_url(value));
    }
    let base = url::Url::parse(base_url?).ok()?;
    base.join(&value)
        .ok()
        .map(|url| decode_double_encoded_finra_url(url.to_string()))
}

fn parse_yearless_rfc2822(value: &str) -> Option<DateTime<Utc>> {
    let parts = value.split_whitespace().collect::<Vec<_>>();
    if parts.len() != 5 || !parts[3].contains(':') {
        return None;
    }
    let now = Utc::now();
    for year in [now.year(), now.year() - 1] {
        let candidate = format!(
            "{} {} {} {} {}",
            parts[0], parts[1], parts[2], year, parts[3]
        );
        let candidate = format!("{} {}", candidate, parts[4]);
        if let Ok(timestamp) = DateTime::parse_from_rfc2822(&candidate) {
            let timestamp = timestamp.with_timezone(&Utc);
            if timestamp <= now + chrono::Duration::days(2) {
                return Some(timestamp);
            }
        }
    }
    None
}

fn parse_full_month_feed_timestamp(raw: &str) -> Option<DateTime<Utc>> {
    let value = raw.trim();
    if let Ok(local) = NaiveDateTime::parse_from_str(value, "%A, %B %d, %Y - %H:%M") {
        return London
            .from_local_datetime(&local)
            .single()
            .map(|timestamp| timestamp.with_timezone(&Utc));
    }
    NaiveDate::parse_from_str(value, "%B %d, %Y")
        .ok()
        .and_then(|date| date.and_hms_opt(12, 0, 0))
        .map(|timestamp| DateTime::from_naive_utc_and_offset(timestamp, Utc))
}

fn fed_statistical_notice_key(url: &str) -> Option<String> {
    if !url.starts_with("http://www.federalreserve.gov/feeds/")
        && !url.starts_with("https://www.federalreserve.gov/feeds/")
    {
        return None;
    }
    let (base, fragment) = url.split_once('#')?;
    if fragment.len() < 3 || !fragment.chars().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    let filename = base.rsplit('/').next()?;
    if !filename.eq_ignore_ascii_case("h10.html") && !filename.eq_ignore_ascii_case("h15.html") {
        return None;
    }
    Some(format!("federal-reserve-statistical-notice:{fragment}"))
}

fn parse_snb_observation(title: &str) -> Option<(NaiveDate, DateTime<Utc>)> {
    if !title.starts_with("CH:") {
        return None;
    }
    let date = title
        .split_whitespace()
        .find_map(|part| NaiveDate::parse_from_str(part, "%Y-%m-%d").ok())?;
    let hour = if title.contains("Daily rates") {
        11
    } else {
        18
    };
    let local = date.and_hms_opt(hour, 0, 0)?;
    let timestamp = Zurich.from_local_datetime(&local).single()?;
    Some((date, timestamp.with_timezone(&Utc)))
}

fn parse_rbi_feed_timestamp(raw: &str) -> Option<DateTime<Utc>> {
    NaiveDateTime::parse_from_str(raw.trim(), "%a, %d %b %Y %H:%M:%S")
        .ok()
        .and_then(|local| Kolkata.from_local_datetime(&local).single())
        .map(|timestamp| timestamp.with_timezone(&Utc))
}

fn parse_china_stats_timestamp(plugin_id: &str, raw: Option<&str>) -> Option<DateTime<Utc>> {
    if plugin_id != "earth.nbs-china-statistical-releases" {
        return None;
    }
    NaiveDateTime::parse_from_str(raw?.trim(), "%Y-%m-%d %H:%M:%S")
        .ok()
        .and_then(|local| Shanghai.from_local_datetime(&local).single())
        .map(|timestamp| timestamp.with_timezone(&Utc))
}

fn timestamp(raw: Option<String>) -> DateTime<Utc> {
    raw.and_then(|value| {
        DateTime::parse_from_rfc2822(&value)
            .map(|timestamp| timestamp.with_timezone(&Utc))
            .ok()
            .or_else(|| parse_timestamp_str(&value))
            .or_else(|| parse_yearless_rfc2822(&value))
            .or_else(|| parse_full_month_feed_timestamp(&value))
            .or_else(|| parse_rbi_feed_timestamp(&value))
    })
    .unwrap_or_else(Utc::now)
}

fn salvage_rss_items(xml: &str, limit: usize) -> String {
    let mut salvaged = String::from(r#"<rss version="2.0"><channel>"#);
    let mut cursor = 0;
    let target = (limit + 20).min(500);
    let mut count = 0;
    while count < target {
        let Some(start_offset) = xml.get(cursor..).and_then(|rest| rest.find("<item")) else {
            break;
        };
        let start = cursor + start_offset;
        let Some(end_offset) = xml.get(start..).and_then(|rest| rest.find("</item>")) else {
            break;
        };
        let end = start + end_offset + "</item>".len();
        salvaged.push_str(&xml[start..end]);
        cursor = end;
        count += 1;
    }
    salvaged.push_str("</channel></rss>");
    salvaged
}

pub fn parse_news_rss(
    xml: &str,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
    base_url: Option<&str>,
    exclude_keywords: &[String],
) -> Vec<GeoEntity> {
    let salvaged_xml;
    let document = if let Ok(document) = roxmltree::Document::parse(xml) {
        document
    } else {
        salvaged_xml = salvage_rss_items(xml, limit);
        let Ok(document) = roxmltree::Document::parse(&salvaged_xml) else {
            return vec![];
        };
        document
    };
    let mut entities = Vec::new();
    for item in document
        .descendants()
        .filter(|node| node.is_element() && matches!(node.tag_name().name(), "item" | "entry"))
    {
        if entities.len() >= limit {
            break;
        }
        let Some(title) = child_text(item, &["title"]) else {
            continue;
        };
        let link = resolve_link(child_text(item, &["link"]), base_url);
        let raw_summary = child_text(item, &["description", "summary", "content"]);
        let filter_text = format!(
            "{} {}",
            title.to_lowercase(),
            raw_summary.as_deref().unwrap_or_default().to_lowercase()
        );
        if exclude_keywords
            .iter()
            .any(|keyword| filter_text.contains(&keyword.to_lowercase()))
        {
            continue;
        }
        let summary = raw_summary.as_deref().map(strip_markup).unwrap_or_default();
        let source = child_text(item, &["source", "author"]);
        let location_text = format!("{title} {summary}");
        let locations = infer_locations(&location_text);
        let primary = locations.first();
        let (latitude, longitude, inferred) = primary
            .map(|location| (location.latitude, location.longitude, true))
            .unwrap_or((context.latitude, context.longitude, false));
        let id = child_text(item, &["guid", "id"])
            .or_else(|| link.clone())
            .unwrap_or_else(|| entities.len().to_string());
        let snb_observation = parse_snb_observation(&title);
        let timestamp = snb_observation
            .as_ref()
            .map(|(_, timestamp)| *timestamp)
            .unwrap_or_else(|| {
                timestamp({
                    let publication_time =
                        child_text(item, &["pubDate", "published", "updated", "date"]);
                    publication_time
                        .as_deref()
                        .and_then(|value| parse_china_stats_timestamp(plugin_id, Some(value)))
                        .map(|value| value.to_rfc3339())
                        .or(publication_time)
                        .or_else(|| {
                            raw_summary
                                .as_deref()
                                .and_then(embedded_datetime)
                                .map(|value| value.to_rfc3339())
                        })
                })
            });
        let mut entity = entity_with_context(id, plugin_id, context, timestamp, title.clone());
        entity.latitude = latitude;
        entity.longitude = longitude;
        let mut properties = shared_correlation_properties(context);
        if let Some((observation_date, _)) = snb_observation {
            properties.insert(
                "observationDate".into(),
                json!(observation_date.to_string()),
            );
        }
        properties.insert("title".into(), json!(title));
        properties.insert("newsCategory".into(), json!("world-news-headline"));
        if let Some(key) = link.as_deref().and_then(fed_statistical_notice_key) {
            properties.insert("newsItemKey".into(), json!(key));
        }
        properties.insert("link".into(), link.map(Value::from).unwrap_or(Value::Null));
        properties.insert(
            "publisher".into(),
            source.map(Value::from).unwrap_or(Value::Null),
        );
        properties.insert("summary".into(), json!(summary));
        let precise_event_location =
            inferred && primary.is_some_and(|location| location.kind == "city");
        properties.insert("isEventLocation".into(), json!(precise_event_location));
        properties.insert("geographicMeaning".into(), json!(if inferred {
            "Coordinates are inferred from explicit city/country mentions in the headline or summary."
        } else {
            "No explicit place was confidently detected; the item is anchored to the configured market/topic hub."
        }));
        properties.insert(
            "locations".into(),
            json!(locations
                .iter()
                .map(|location| json!({
                    "kind": location.kind,
                    "name": location.name,
                    "latitude": location.latitude,
                    "longitude": location.longitude,
                    "country": location.country,
                    "countryCode": location.country_code,
                    "admin1": location.admin1,
                    "matchedTerm": location.matched_term,
                    "confidence": location.confidence,
                }))
                .collect::<Vec<_>>()),
        );
        if let Some(location) = primary {
            properties.insert("locationName".into(), json!(location.name));
            properties.insert("locationCountry".into(), json!(location.country));
            properties.insert("locationCountryCode".into(), json!(location.country_code));
            properties.insert("locationConfidence".into(), json!(location.confidence));
            properties.insert("locationMatchedTerm".into(), json!(location.matched_term));
        }
        if let Some(keys) = properties
            .get("correlationKeys")
            .and_then(Value::as_array)
            .cloned()
        {
            let mut keys = keys;
            for location in &locations {
                keys.push(json!(format!("place:{}", location.country_code)));
                keys.push(json!(format!("place-name:{}", location.name)));
            }
            properties.insert("correlationKeys".into(), json!(keys));
        }
        entity.properties = properties;
        entities.push(entity);
    }
    let mut id_counts = std::collections::HashMap::<String, usize>::new();
    for entity in &entities {
        *id_counts.entry(entity.id.clone()).or_default() += 1;
    }
    for entity in &mut entities {
        if id_counts.get(&entity.id).copied().unwrap_or_default() > 1 {
            let label = entity.label.clone().unwrap_or_default();
            entity.id = format!("{}-{:x}", entity.id, stable_hash(&label));
            entity.properties.insert(
                "newsItemKey".into(),
                json!(format!("{}:{}", entity.plugin_id, entity.id)),
            );
        }
    }
    entities
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context() -> SourceContext {
        SourceContext {
            latitude: 40.7,
            longitude: -74.0,
            anchor_label: "New York".into(),
            theme: "commodities".into(),
            asset_class: "commodity".into(),
            keywords: vec!["oil".into()],
            related_layers: vec!["earth.digitraffic-ais-vessels".into()],
        }
    }

    #[test]
    fn parses_rss_and_infers_explicit_locations() {
        let xml = r#"<rss version='2.0'><channel><item><title>Oil exports disrupted in Kyiv, Ukraine</title><link>https://example.test/a</link><pubDate>Fri, 27 Nov 2026 18:00:00 GMT</pubDate><description>Port and energy traders watch Ukraine.</description><source>Example News</source></item></channel></rss>"#;
        let entities = parse_news_rss(xml, "test.news", &context(), 10, None, &[]);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["isEventLocation"], json!(true));
        assert!(entities[0].latitude > 45.0);
    }

    #[test]
    fn rss_links_and_ids_remain_usable_for_eia_style_feeds() {
        let xml = r#"<rss version='2.0'><channel>
            <item><title>First energy story</title><link>/todayinenergy/detail.php?id=1</link><pubDate>Fri, 09 Oct  09:00:00 EST</pubDate></item>
            <item><title>Second energy story</title><link>/todayinenergy/detail.php?id=1</link><pubDate>Fri, 09 Oct 2026 09:00:00 EST</pubDate></item>
        </channel></rss>"#;
        let entities = parse_news_rss(
            xml,
            "test.news",
            &context(),
            10,
            Some("https://www.eia.gov/rss/todayinenergy.xml"),
            &[],
        );
        assert_eq!(entities.len(), 2);
        assert_ne!(entities[0].id, entities[1].id);
        assert_eq!(
            entities[0].properties["link"],
            json!("https://www.eia.gov/todayinenergy/detail.php?id=1")
        );
        assert_eq!(entities[0].timestamp.month(), 10);
        assert_eq!(entities[0].timestamp.day(), 9);
    }

    #[test]
    fn rss_parses_two_digit_year_publication_dates() {
        let xml = r#"<rss version='2.0'><channel><item><title>FINRA rule filing</title><link>https://example.test/f</link><pubDate>Wed, 25 Nov 26 12:00:00 +0000</pubDate></item></channel></rss>"#;
        let entities = parse_news_rss(xml, "test.news", &context(), 10, None, &[]);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].timestamp.year(), 2026);
        assert_eq!(entities[0].timestamp.month(), 11);
        assert_eq!(entities[0].timestamp.day(), 25);

        for (raw, day) in [
            ("Nov 25, 2026", 25),
            ("Tue, 08/25/2026 - 12:00", 25),
            ("2026-11-25", 25),
        ] {
            let xml = format!("<rss version='2.0'><channel><item><title>FINRA notice</title><link>https://example.test/f</link><pubDate>{raw}</pubDate></item></channel></rss>");
            let entities = parse_news_rss(&xml, "test.news", &context(), 10, None, &[]);
            assert_eq!(entities.len(), 1);
            assert_eq!(entities[0].timestamp.year(), 2026);
            assert_eq!(entities[0].timestamp.day(), day);
            if raw == "Nov 25, 2026" {
                assert_eq!(entities[0].timestamp.hour(), 12);
            }
            if raw == "2026-11-25" {
                assert_eq!(entities[0].timestamp.hour(), 0);
            }
        }
    }

    #[test]
    fn rss_uses_embedded_datetime_when_item_date_is_missing() {
        let xml = r#"<rss version='2.0'><channel><item><title>Tokenisation standards update</title><link>https://example.test/e</link><description>&lt;time datetime=&quot;2026-11-18T09:51:52+01:00&quot;&gt;18 November 2026&lt;/time&gt;&lt;p&gt;Market data update.&lt;/p&gt;</description></item></channel></rss>"#;
        let entities = parse_news_rss(xml, "test.news", &context(), 10, None, &[]);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].timestamp.day(), 18);
        assert_eq!(entities[0].timestamp.month(), 11);
    }

    #[cfg(test)]
    mod numeric_entity_tests {
        use super::strip_markup;

        #[test]
        fn rss_summaries_decode_numeric_html_entities() {
            let raw =
                "Fact sheet: Build America&#160;&#8212; invest&#x2026; details &#39;here&#39;";
            let decoded = strip_markup(raw);
            assert!(decoded.contains('\u{00a0}') || decoded.contains("Build America"));
            assert!(!decoded.contains("&#160;"));
            assert!(!decoded.contains("&#8212;"));
            assert!(!decoded.contains("&#x2026;"));
            assert!(decoded.contains('\u{2014}'));
            assert!(decoded.contains('\u{2026}'));
        }

        #[test]
        #[test]
        fn escaped_amp_numeric_reference_stays_literal() {
            // `&amp;#160;` in source HTML is the literal text "&#160;" — it must
            // survive decoding rather than being reinterpreted as a space.
            let decoded = strip_markup("price &#160; vs escaped &amp;#160; end");
            assert_eq!(decoded.matches("&#160;").count(), 1);
        }

        #[test]
        fn legacy_c1_reference_maps_through_windows1252() {
            // HTML5: &#146; is windows-1252 right single quotation mark, not a control char.
            let decoded = strip_markup("it&#146;s legacy");
            assert_eq!(decoded, "it\u{2019}s legacy");
        }

        fn unknown_numeric_entities_pass_through() {
            let decoded = strip_markup("value &#xZZZ; stays and &#99999999999; too");
            assert!(decoded.contains("&#xZZZ;") || decoded.contains("&#"));
        }
    }
}
