use crate::support::{as_f64, as_string, parse_timestamp_str};
use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};
use chrono::{DateTime, NaiveDate, Utc};
use serde_json::{json, Value};
use wwv_core::GeoEntity;

fn strings(value: Option<&Value>) -> Vec<String> {
    value
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}
fn trial_date(raw: Option<String>) -> Option<DateTime<Utc>> {
    let raw = raw?;
    for format in ["%Y-%m-%d", "%Y-%m", "%Y"] {
        if let Ok(date) = NaiveDate::parse_from_str(&raw, format) {
            return date
                .and_hms_opt(12, 0, 0)
                .map(|n| DateTime::from_naive_utc_and_offset(n, Utc));
        }
    }
    parse_timestamp_str(&raw)
}
fn insert_text(map: &mut serde_json::Map<String, Value>, value: Option<String>, key: &str) {
    if let Some(value) = value.filter(|v| !v.is_empty()) {
        map.insert(key.into(), json!(value));
    }
}
pub fn parse_clinicaltrials(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    therapeutic_area: &str,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(rows) = payload.get("studies").and_then(Value::as_array) else {
        return vec![];
    };
    rows.iter().take(limit).filter_map(|row|{
  let protocol=row.get("protocolSection")?;
  let idmod=protocol.get("identificationModule")?;
  let nct=as_string(idmod.get("nctId"))?;
  let statusmod=protocol.get("statusModule").cloned().unwrap_or_else(||json!({}));
  let design=protocol.get("designModule").cloned().unwrap_or_else(||json!({}));
  let sponsor=protocol.get("sponsorCollaboratorsModule").and_then(|m|m.get("leadSponsor")).and_then(|m|as_string(m.get("name"))).unwrap_or_else(||"Unknown sponsor".into());
  let brief=as_string(idmod.get("briefTitle")).unwrap_or_else(||nct.clone());
  let update=as_string(statusmod.get("lastUpdatePostDateStruct").and_then(|v|v.get("date")))
      .or_else(||as_string(statusmod.get("lastUpdateSubmitDate")))
      .or_else(||as_string(statusmod.get("studyFirstPostDateStruct").and_then(|v|v.get("date"))));
  let timestamp=trial_date(update.clone()).unwrap_or_else(Utc::now);
  let status=as_string(statusmod.get("overallStatus")).unwrap_or_else(||"unknown".into());
  let phases=strings(design.get("phases"));
  let phase=phases.join("/");
  let title=format!("Clinical trial {nct}: {brief}");
  let mut entity=entity_with_context(nct.clone(),plugin_id,context,timestamp,title.clone());
  let locations=protocol.get("contactsLocationsModule").and_then(|m|m.get("locations")).and_then(Value::as_array).cloned().unwrap_or_default();
  if let Some(point)=locations.iter().find_map(|loc|loc.get("geoPoint")) {
      if let (Some(lat),Some(lon))=(as_f64(point.get("lat")),as_f64(point.get("lon"))) {entity.latitude=lat;entity.longitude=lon;}
  }
  let mut p=shared_correlation_properties(context);
  p.insert("title".into(),json!(title));p.insert("publisher".into(),json!("ClinicalTrials.gov / US National Library of Medicine"));
  p.insert("newsCategory".into(),json!("clinical-trial-catalyst"));p.insert("datasetKind".into(),json!("clinical-trial"));
  p.insert("nctId".into(),json!(nct.clone()));p.insert("sponsorName".into(),json!(sponsor.clone()));p.insert("overallStatus".into(),json!(status.clone()));
  p.insert("therapeuticArea".into(),json!(therapeutic_area));p.insert("phases".into(),json!(phases));p.insert("phase".into(),json!(phase.clone()));
  insert_text(&mut p,as_string(idmod.get("officialTitle")),"officialTitle");insert_text(&mut p,as_string(idmod.get("acronym")),"acronym");
  p.insert("conditions".into(),json!(strings(protocol.get("conditionsModule").and_then(|m|m.get("conditions")))));
  p.insert("keywords".into(),json!(strings(protocol.get("conditionsModule").and_then(|m|m.get("keywords")))));
  let interventions=protocol.get("armsInterventionsModule").and_then(|m|m.get("interventions")).and_then(Value::as_array).cloned().unwrap_or_default();
  p.insert("interventionNames".into(),json!(interventions.iter().filter_map(|x|as_string(x.get("name"))).collect::<Vec<_>>()));
  p.insert("interventionTypes".into(),json!(interventions.iter().filter_map(|x|as_string(x.get("type"))).collect::<Vec<_>>()));
  if let Some(info)=design.get("enrollmentInfo") {p.insert("enrollmentCount".into(),info.get("count").cloned().unwrap_or(Value::Null));insert_text(&mut p,as_string(info.get("type")),"enrollmentType");}
  p.insert("hasResults".into(),row.get("hasResults").cloned().unwrap_or(json!(false)));
  let oversight=protocol.get("oversightModule").cloned().unwrap_or_else(||json!({}));
  p.insert("fdaRegulatedDrug".into(),oversight.get("isFdaRegulatedDrug").cloned().unwrap_or(Value::Null));p.insert("fdaRegulatedDevice".into(),oversight.get("isFdaRegulatedDevice").cloned().unwrap_or(Value::Null));
  for (api,out) in [("startDateStruct","startDate"),("primaryCompletionDateStruct","primaryCompletionDate"),("completionDateStruct","completionDate"),("studyFirstPostDateStruct","firstPostedDate"),("lastUpdatePostDateStruct","lastUpdatePostedDate")] {
    insert_text(&mut p,as_string(statusmod.get(api).and_then(|v|v.get("date"))),out);
  }
  p.insert("locationCount".into(),json!(locations.len()));
  p.insert("locationCountries".into(),json!(locations.iter().filter_map(|x|as_string(x.get("country"))).collect::<std::collections::BTreeSet<_>>().into_iter().collect::<Vec<_>>()));
  if let Some(first)=locations.first(){insert_text(&mut p,as_string(first.get("city")),"primaryCity");insert_text(&mut p,as_string(first.get("state")),"primaryState");insert_text(&mut p,as_string(first.get("country")),"primaryCountry");}
  let primary_outcomes=protocol.get("outcomesModule").and_then(|m|m.get("primaryOutcomes")).and_then(Value::as_array).map(Vec::len).unwrap_or(0);
  p.insert("primaryOutcomeCount".into(),json!(primary_outcomes));
  p.insert("geographicMeaning".into(),json!("First listed clinical-trial site coordinates; sponsors and trials are commonly multinational, so geography is site exposure rather than full corporate or patient footprint."));
  p.insert("keyLevels".into(),json!({"method":"Clinical-trial event levels","primaryCompletionDate":as_string(statusmod.get("primaryCompletionDateStruct").and_then(|v|v.get("date"))),"completionDate":as_string(statusmod.get("completionDateStruct").and_then(|v|v.get("date"))),"lastUpdatePostedDate":update,"phase":phase,"status":status}));
  p.insert("marketStructureAnalysis".into(),json!({"alias":"MSA","method":"ClinicalTrials.gov biotech-catalyst analysis using phase, recruiting status, enrollment, FDA-regulated product flags, primary completion timing, results availability, sponsor and therapeutic-area correlations.","therapeuticArea":therapeutic_area,"sponsor":sponsor,"phase":phase,"status":status,"primaryOutcomeCount":primary_outcomes}));
  if let Some(existing)=p.get("correlationKeys").and_then(Value::as_array).cloned(){let mut keys=existing;keys.extend([json!("clinical-trials"),json!("biotech-catalysts"),json!("pharma-pipeline"),json!(format!("trial-phase:{}",phase.to_ascii_lowercase().replace(' ',"-")))]);keys.sort_by(|a,b|a.as_str().cmp(&b.as_str()));keys.dedup();p.insert("correlationKeys".into(),json!(keys));}
  entity.properties=p;Some(entity)
 }).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    fn ctx() -> SourceContext {
        SourceContext {
            latitude: 39.0,
            longitude: -77.0,
            anchor_label: "US".into(),
            theme: "health".into(),
            asset_class: "healthcare".into(),
            keywords: vec![],
            related_layers: vec![],
        }
    }
    #[test]
    fn parses_trial() {
        let p = json!({"studies":[{"protocolSection":{"identificationModule":{"nctId":"NCT1","briefTitle":"T"},"statusModule":{"overallStatus":"RECRUITING"},"sponsorCollaboratorsModule":{"leadSponsor":{"name":"S"}}}}]});
        assert_eq!(
            parse_clinicaltrials(&p, "earth.test", &ctx(), "oncology", 1).len(),
            1
        )
    }
}
