use crate::support::{as_string, parse_timestamp_str};
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, NaiveDate, Utc};
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn row_value<'a>(row: &'a Value, key: &str, index: usize) -> Option<&'a Value> {
    row.get(key)
        .and_then(Value::as_array)
        .and_then(|values| values.get(index))
}

fn sec_timestamp(recent: &Value, index: usize) -> DateTime<Utc> {
    if let Some(value) = row_value(recent, "acceptanceDateTime", index).and_then(Value::as_str) {
        if let Ok(timestamp) = DateTime::parse_from_rfc3339(value) {
            return timestamp.with_timezone(&Utc);
        }
    }
    if let Some(value) = row_value(recent, "filingDate", index).and_then(Value::as_str) {
        if let Some(timestamp) = parse_timestamp_str(value) {
            return timestamp;
        }
        if let Ok(date) = NaiveDate::parse_from_str(value, "%Y-%m-%d") {
            if let Some(timestamp) = date.and_hms_opt(0, 0, 0) {
                return DateTime::from_naive_utc_and_offset(timestamp, Utc);
            }
        }
    }
    Utc::now()
}

fn payload_cik(value: Option<&Value>) -> u64 {
    value
        .and_then(|value| {
            value.as_u64().or_else(|| {
                value
                    .as_str()
                    .and_then(|text| text.trim().parse::<u64>().ok())
            })
        })
        .unwrap_or_default()
}

fn filing_link(cik: u64, accession: &str, primary_document: Option<&str>) -> Option<String> {
    let document = primary_document?;
    Some(format!(
        "https://www.sec.gov/Archives/edgar/data/{}/{}/{}",
        cik,
        accession.replace('-', ""),
        document
    ))
}

pub fn parse_sec_company_filings(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(recent) = payload
        .get("filings")
        .and_then(|filings| filings.get("recent"))
    else {
        return vec![];
    };
    let Some(accessions) = recent.get("accessionNumber").and_then(Value::as_array) else {
        return vec![];
    };
    let cik = payload_cik(payload.get("cik"));
    let company = as_string(payload.get("name")).unwrap_or_else(|| context.anchor_label.clone());
    let tickers = payload
        .get("tickers")
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let ticker = tickers.first().cloned().unwrap_or_else(|| company.clone());

    accessions
        .iter()
        .filter_map(Value::as_str)
        .take(limit)
        .enumerate()
        .map(|(index, accession)| {
            let form = row_value(recent, "form", index)
                .and_then(Value::as_str)
                .unwrap_or("filing");
            let primary_document = row_value(recent, "primaryDocument", index)
                .and_then(Value::as_str);
            let items = row_value(recent, "items", index)
                .and_then(Value::as_str)
                .unwrap_or_default();
            let report_date = row_value(recent, "reportDate", index)
                .and_then(Value::as_str)
                .unwrap_or_default();
            let filing_date = row_value(recent, "filingDate", index)
                .and_then(Value::as_str)
                .unwrap_or_default();
            let timestamp = sec_timestamp(recent, index);
            let label = format!("{ticker} {form} filing");
            let mut entity = entity_with_context(
                accession.replace('-', ""),
                plugin_id,
                context,
                timestamp,
                label,
            );
            let mut properties = shared_correlation_properties(context);
            properties.insert("company".into(), json!(company));
            properties.insert("ticker".into(), json!(ticker));
            properties.insert("tickers".into(), json!(tickers));
            properties.insert("secCik".into(), json!(cik));
            properties.insert("accessionNumber".into(), json!(accession));
            properties.insert("formType".into(), json!(form));
            properties.insert("filingDate".into(), json!(filing_date));
            properties.insert("reportDate".into(), json!(report_date));
            properties.insert("items".into(), json!(items));
            properties.insert("primaryDocument".into(), json!(primary_document));
            properties.insert(
                "link".into(),
                json!(filing_link(cik, accession, primary_document)),
            );
            properties.insert("newsCategory".into(), json!("sec-filing"));
            properties.insert("eventType".into(), json!(match form {
                "8-K" => "material-corporate-event",
                "10-Q" => "quarterly-results",
                "10-K" => "annual-results",
                "4" => "insider-transaction",
                _ if form.starts_with("SC 13") || form.starts_with("SCHEDULE 13") => {
                    "ownership-disclosure"
                }
                _ if form.starts_with("NT ") => "late-filing-notification",
                "SC 13D" | "SC 13G" => "ownership-disclosure",
                _ if form.starts_with("SC 13") || form.starts_with("SCHEDULE 13") => {
                    "ownership-disclosure"
                }
                _ if form.starts_with("NT ") => "late-filing-notification",
                "SC 13D" | "SC 13G" => "ownership-disclosure",
                "SC 13D" | "SC 13G" | "SC 13D/A" | "SC 13G/A" | "SCHEDULE 13D"
                | "SCHEDULE 13G" | "SCHEDULE 13D/A" | "SCHEDULE 13G/A" => "ownership-disclosure",
                _ => "corporate-disclosure",
            }));
            properties.insert(
                "correlationKeys".to_string(),
                json!([
                    format!("ticker:{}", ticker.to_ascii_lowercase()),
                    format!("sec-form:{form}"),
                    format!("theme:{}", context.theme),
                    format!("asset-class:{}", context.asset_class),
                ]),
            );
            properties.insert("isEventLocation".into(), json!(false));
            properties.insert("geographicMeaning".into(), json!(
                "Entities are anchored to the issuer headquarters/market anchor; filing events are corporate disclosures rather than physical incidents at that coordinate."
            ));
            entity.properties = properties;
            entity
        })
        .collect()
}

fn atom_child_text(node: roxmltree::Node<'_, '_>, names: &[&str]) -> Option<String> {
    node.children()
        .find(|child| child.is_element() && names.contains(&child.tag_name().name()))
        .and_then(|child| {
            if child.tag_name().name() == "link" && child.text().is_none() {
                child.attribute("href").map(str::to_owned)
            } else {
                child.text().map(str::to_owned)
            }
        })
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn strip_summary_markup(raw: &str) -> String {
    let mut output = String::new();
    let mut in_tag = false;
    for character in raw.chars() {
        match character {
            '<' => in_tag = true,
            '>' if in_tag => {
                in_tag = false;
                output.push(' ');
            }
            _ if !in_tag => output.push(character),
            _ => {}
        }
    }
    output.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn parse_current_title(title: &str) -> (String, String, Option<u64>, Option<String>) {
    let (form, rest) = title
        .split_once(" - ")
        .map(|(form, rest)| (form.trim(), rest.trim()))
        .unwrap_or(("filing", title.trim()));
    let mut rest = rest.to_owned();
    let mut role = None;
    for suffix in [
        " (Filer)",
        " (Reporting)",
        " (Issuer)",
        " (Filed by)",
        " (Subject)",
    ] {
        if let Some(stripped) = rest.strip_suffix(suffix) {
            rest = stripped.to_owned();
            role = Some(
                suffix
                    .trim()
                    .trim_start_matches('(')
                    .trim_end_matches(')')
                    .to_owned(),
            );
            break;
        }
    }
    if let Some((company, cik)) = rest.rsplit_once(" (") {
        return (
            form.to_owned(),
            company.trim().to_owned(),
            cik.trim_end_matches(')').parse::<u64>().ok(),
            role,
        );
    }
    (form.to_owned(), rest, None, role)
}

fn accession_from_atom_id(raw: Option<String>, link: Option<&str>) -> Option<String> {
    raw.as_deref()
        .and_then(|value| value.split("accession-number=").nth(1).map(str::to_owned))
        .or_else(|| {
            link.and_then(|link| {
                link.rsplit('/')
                    .next()
                    .and_then(|name| name.strip_suffix("-index.htm"))
                    .map(str::to_owned)
            })
        })
}

fn extract_8k_items(summary: &str) -> Vec<String> {
    summary
        .split("Item ")
        .skip(1)
        .filter_map(|segment| {
            let item = segment.trim();
            (!item.is_empty()).then(|| item.chars().take(180).collect::<String>())
        })
        .collect()
}

fn current_event_type(form: &str, items: &[String]) -> &'static str {
    // NT 10-Q/NT 10-K (12b-25 late-filing notifications) are among the most
    // material disclosures a company can make — NVDA's 2026-12-04 NT 10-Q
    // admitted ICFR material weaknesses. Exact string matches below never
    // fired for them because the form is prefixed "NT ".
    if form == "4" {
        "insider-transaction"
    } else if form.starts_with("SC 13") || form.starts_with("SCHEDULE 13") {
        "ownership-disclosure"
    } else if form.starts_with("NT ") {
        "late-filing-notification"
    } else if form == "10-Q" {
        "quarterly-results"
    } else if form == "10-K" {
        "annual-results"
    } else if form == "S-1" {
        "registration-or-ipo"
    } else if form == "8-K" && items.iter().any(|item| item.starts_with("2.02")) {
        "earnings-or-results-event"
    } else if form == "8-K" && items.iter().any(|item| item.starts_with("5.02")) {
        "management-or-board-event"
    } else if form == "8-K"
        && items
            .iter()
            .any(|item| item.starts_with("1.01") || item.starts_with("1.02"))
    {
        "material-agreement-event"
    } else {
        "material-corporate-event"
    }
}

#[derive(Debug)]
struct CurrentFilingRow {
    title: String,
    company: String,
    cik: Option<u64>,
    role: Option<String>,
    form: String,
    accession: String,
    link: Option<String>,
    summary: String,
    timestamp: DateTime<Utc>,
}

/// Parse SEC EDGAR latest-filings Atom feeds into structured market-event entities.
/// Ownership feeds can contain both Reporting and Issuer entries for one accession;
/// group those rows so store replacement never collapses two entries into one ID.
pub fn parse_sec_current_filings_atom(
    xml: &str,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
    accepted_forms: Option<&[String]>,
) -> Vec<GeoEntity> {
    let Ok(document) = roxmltree::Document::parse(xml) else {
        return vec![];
    };
    let mut rows = Vec::new();
    for entry in document
        .descendants()
        .filter(|node| node.is_element() && node.tag_name().name() == "entry")
    {
        let Some(title) = atom_child_text(entry, &["title"]) else {
            continue;
        };
        let link = atom_child_text(entry, &["link"]);
        let accession = accession_from_atom_id(atom_child_text(entry, &["id"]), link.as_deref())
            .unwrap_or_else(|| rows.len().to_string());
        let summary = atom_child_text(entry, &["summary"])
            .map(|value| strip_summary_markup(&value))
            .unwrap_or_default();
        let (form, company, cik, role) = parse_current_title(&title);
        if accepted_forms.map_or(false, |forms| {
            !forms.iter().any(|accepted| accepted == &form)
        }) {
            continue;
        }
        let timestamp = atom_child_text(entry, &["updated", "published"])
            .and_then(|value| {
                DateTime::parse_from_rfc3339(&value)
                    .map(|timestamp| timestamp.with_timezone(&Utc))
                    .ok()
                    .or_else(|| parse_timestamp_str(&value))
            })
            .unwrap_or_else(Utc::now);
        rows.push(CurrentFilingRow {
            title,
            company,
            cik,
            role,
            form,
            accession,
            link,
            summary,
            timestamp,
        });
    }

    let mut groups: Vec<(String, Vec<CurrentFilingRow>)> = Vec::new();
    for row in rows {
        if let Some((_, rows)) = groups
            .iter_mut()
            .find(|(accession, _)| *accession == row.accession)
        {
            rows.push(row);
        } else {
            groups.push((row.accession.clone(), vec![row]));
        }
    }

    groups
        .into_iter()
        .take(limit)
        .map(|(accession, rows)| {
            let primary = rows
                .iter()
                .find(|row| row.role.as_deref() == Some("Reporting"))
                .or_else(|| rows.iter().find(|row| matches!(row.role.as_deref(), Some("Filer") | Some("Filed by"))))
                .unwrap_or(&rows[0]);
            let issuer = rows
                .iter()
                .find(|row| matches!(row.role.as_deref(), Some("Issuer") | Some("Subject")));
            let reporting_owner = rows
                .iter()
                .find(|row| matches!(row.role.as_deref(), Some("Reporting") | Some("Filed by")));
            let subject_company = issuer
                .map(|row| row.company.clone())
                .unwrap_or_else(|| primary.company.clone());
            let label = if let Some(owner) = reporting_owner {
                if owner.company != subject_company {
                    format!("{} / {} {} filing", owner.company, subject_company, primary.form)
                } else {
                    format!("{} {} filing", subject_company, primary.form)
                }
            } else {
                format!("{} {} filing", subject_company, primary.form)
            };
            let items = extract_8k_items(&primary.summary);
            let mut entity = entity_with_context(
                accession.replace('-', ""),
                plugin_id,
                context,
                primary.timestamp,
                label,
            );
            let mut properties = shared_correlation_properties(context);
            properties.insert("title".into(), json!(primary.title));
            properties.insert("company".into(), json!(subject_company));
            properties.insert("secCik".into(), json!(issuer.and_then(|row| row.cik.clone()).or_else(|| primary.cik.clone())));
            properties.insert("formType".into(), json!(primary.form));
            properties.insert("accessionNumber".into(), json!(accession));
            properties.insert("entryRole".into(), json!(primary.role));
            properties.insert("reportingOwner".into(), json!(reporting_owner.map(|row| row.company.clone())));
            properties.insert("reportingOwnerCik".into(), json!(reporting_owner.and_then(|row| row.cik.clone())));
            properties.insert("relatedEntryCount".into(), json!(rows.len()));
            properties.insert("summary".into(), json!(primary.summary));
            properties.insert("items".into(), json!(items));
            properties.insert("link".into(), json!(primary.link));
            properties.insert("newsCategory".into(), json!("sec-current-filing"));
            properties.insert("eventType".into(), json!(current_event_type(&primary.form, &items)));
            properties.insert("isEventLocation".into(), json!(false));
            properties.insert("geographicMeaning".into(), json!(
                "Entities are anchored to SEC/market-regulatory context in Washington DC; the filing is a corporate disclosure, not a physical event at that coordinate."
            ));
            if let Some(keys) = properties
                .get("correlationKeys")
                .and_then(Value::as_array)
                .cloned()
            {
                let mut keys = keys;
                keys.push(json!(format!("sec-form:{}", primary.form)));
                keys.push(json!("sec-current-filings"));
                if let Some(company) = reporting_owner.map(|row| row.company.clone()) {
                    keys.push(json!(format!("reporting-owner:{company}")));
                }
                properties.insert("correlationKeys".into(), json!(keys));
            }
            entity.properties = properties;
            entity
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn context() -> SourceContext {
        SourceContext {
            latitude: 37.334,
            longitude: -122.009,
            anchor_label: "Apple headquarters".into(),
            theme: "equities".into(),
            asset_class: "single-stock".into(),
            keywords: vec!["AAPL".into()],
            related_layers: vec![],
        }
    }

    #[test]
    fn parses_recent_sec_filings() {
        let payload = json!({
            "cik": 320193,
            "name": "Apple Inc.",
            "tickers": ["AAPL"],
            "filings": {"recent": {
                "accessionNumber": ["0000320193-26-000001"],
                "filingDate": ["2026-11-20"],
                "acceptanceDateTime": ["2026-11-20T17:00:00.000Z"],
                "reportDate": ["2026-09-27"],
                "form": ["10-K"],
                "items": [""],
                "primaryDocument": ["aapl-20260927.htm"]
            }}
        });
        let entities = parse_sec_company_filings(&payload, "test.sec", &context(), 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["formType"], json!("10-K"));
        assert_eq!(entities[0].properties["eventType"], json!("annual-results"));
        assert!(entities[0].properties["link"]
            .as_str()
            .unwrap()
            .contains("320193"));
        assert!(entities[0].properties["correlationKeys"]
            .as_array()
            .unwrap()
            .iter()
            .any(|key| key == "ticker:aapl"));
    }

    #[test]
    fn parses_string_cik_into_filing_links() {
        let payload = json!({
            "cik": "0000077476",
            "name": "PepsiCo Inc.",
            "tickers": ["PEP"],
            "filings": {"recent": {
                "accessionNumber": ["0001104659-26-130634"],
                "filingDate": ["2026-11-20"],
                "acceptanceDateTime": ["2026-11-20T17:00:00.000Z"],
                "reportDate": [""],
                "form": ["S-3ASR"],
                "items": [""],
                "primaryDocument": ["tm2628616-1_s3asr.htm"]
            }}
        });
        let entities = parse_sec_company_filings(&payload, "test.sec", &context(), 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["secCik"], json!(77476));
        assert!(entities[0].properties["link"]
            .as_str()
            .unwrap()
            .contains("/edgar/data/77476/"));
    }

    #[test]
    fn parses_current_filings_atom() {
        let xml = r#"<?xml version="1.0"?><feed xmlns="http://www.w3.org/2005/Atom"><entry>
            <title>8-K - Example Corp. (0001234567) (Filer)</title>
            <link rel="alternate" type="text/html" href="https://www.sec.gov/Archives/edgar/data/1234567/000123456726000001/0001234567-26-000001-index.htm"/>
            <summary type="html">&lt;b&gt;Filed:&lt;/b&gt; 2026-11-27 &lt;br&gt;Item 2.02: Results of Operations&lt;br&gt;Item 9.01: Exhibits</summary>
            <updated>2026-11-27T17:00:00-05:00</updated>
            <category term="8-K"/>
            <id>urn:tag:sec.gov,2008:accession-number=0001234567-26-000001</id>
        </entry></feed>"#;
        let entities = parse_sec_current_filings_atom(xml, "test.current", &context(), 10, None);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["company"], json!("Example Corp."));
        assert_eq!(entities[0].properties["formType"], json!("8-K"));
        assert_eq!(
            entities[0].properties["eventType"],
            json!("earnings-or-results-event")
        );
        assert!(entities[0].properties["link"]
            .as_str()
            .unwrap()
            .contains("0001234567-26-000001"));
    }

    #[test]
    fn parses_filed_by_subject_and_filters_forms() {
        let xml = r#"<?xml version="1.0"?><feed xmlns="http://www.w3.org/2005/Atom"><entry>
            <title>DFAN14A - Activist Fund LP (0001111111) (Filed by)</title>
            <link href="https://www.sec.gov/Archives/edgar/data/1111111/000111111126000001/0001111111-26-000001-index.htm"/>
            <summary type="html">Proxy solicitation</summary>
            <updated>2026-11-27T17:00:00-05:00</updated>
            <id>urn:tag:sec.gov,2008:accession-number=0001111111-26-000001</id>
        </entry><entry>
            <title>DFAN14A - Target Corp. (0002222222) (Subject)</title>
            <link href="https://www.sec.gov/Archives/edgar/data/1111111/000111111126000001/0001111111-26-000001-index.htm"/>
            <summary type="html">Proxy solicitation</summary>
            <updated>2026-11-27T17:00:00-05:00</updated>
            <id>urn:tag:sec.gov,2008:accession-number=0001111111-26-000001</id>
        </entry><entry>
            <title>CERT - Unrelated Fund (0003333333) (Filer)</title>
            <link href="https://www.sec.gov/Archives/edgar/data/3333333/000333333326000001/0003333333-26-000001-index.htm"/>
            <summary type="html">Certificate</summary>
            <updated>2026-11-27T17:00:00-05:00</updated>
            <id>urn:tag:sec.gov,2008:accession-number=0003333333-26-000001</id>
        </entry></feed>"#;
        let accepted = vec!["DFAN14A".to_owned()];
        let entities =
            parse_sec_current_filings_atom(xml, "test.current", &context(), 10, Some(&accepted));
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["company"], json!("Target Corp."));
        assert_eq!(entities[0].properties["secCik"], json!(2222222));
        assert_eq!(
            entities[0].properties["reportingOwner"],
            json!("Activist Fund LP")
        );
        assert_eq!(entities[0].properties["relatedEntryCount"], json!(2));
    }
}
