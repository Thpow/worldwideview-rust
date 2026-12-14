use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use wwv_core::{PluginManifest, SeederHealth};

#[derive(Default)]
struct GroupCounts {
    total: u64,
    ok: u64,
    error: u64,
    stale: u64,
    never_run: u64,
    failure_count: u64,
    fresh: u64,
}

impl GroupCounts {
    fn add(&mut self, status: &str, stale: bool, failure_count: u64, fresh: bool) {
        self.total += 1;
        self.failure_count += failure_count;
        if stale {
            self.stale += 1;
        }
        if fresh {
            self.fresh += 1;
        }
        match status {
            "ok" => self.ok += 1,
            "error" => self.error += 1,
            "never-run" => self.never_run += 1,
            _ => {}
        }
    }

    fn finish(self) -> Value {
        json!({
            "total": self.total,
            "ok": self.ok,
            "error": self.error,
            "stale": self.stale,
            "neverRun": self.never_run,
            "failureCount": self.failure_count,
            "availabilityPct": pct(self.total - self.error - self.never_run, self.total),
            "freshnessPct": pct(self.fresh, self.total),
        })
    }
}

fn pct(part: u64, total: u64) -> f64 {
    if total == 0 {
        100.0
    } else {
        ((part as f64 / total as f64) * 1000.0).round() / 10.0
    }
}

fn source_family(id: &str) -> String {
    id.strip_prefix("earth.")
        .unwrap_or(id)
        .split('-')
        .next()
        .unwrap_or("other")
        .to_owned()
}

fn group_insert(
    groups: &mut BTreeMap<String, GroupCounts>,
    key: String,
    status: &str,
    stale: bool,
    failures: u64,
    fresh: bool,
) {
    groups
        .entry(key)
        .or_default()
        .add(status, stale, failures, fresh);
}

fn snapshot_fresh(item: Option<&SeederHealth>, now_ms: i64) -> bool {
    let Some(item) = item else {
        return false;
    };
    let Some(last_run) = item.last_run else {
        return false;
    };
    match item.expected_max_age_ms {
        Some(expected_max_age_ms) => now_ms - last_run <= expected_max_age_ms as i64,
        None => !item.stale,
    }
}

fn snapshot_overdue(item: Option<&SeederHealth>, now_ms: i64) -> bool {
    let Some(item) = item else {
        return false;
    };
    match (item.last_run, item.expected_max_age_ms) {
        (Some(last_run), Some(expected_max_age_ms)) => {
            now_ms - last_run > expected_max_age_ms as i64
        }
        _ => false,
    }
}

pub fn ingest_slo_snapshot(
    manifests: &[PluginManifest],
    health: &HashMap<String, SeederHealth>,
    excluded_ids: &BTreeSet<String>,
    now_ms: i64,
) -> Value {
    let mut totals = GroupCounts::default();
    let mut by_category = BTreeMap::<String, GroupCounts>::new();
    let mut by_family = BTreeMap::<String, GroupCounts>::new();
    let mut error_kinds = BTreeMap::<String, (u64, Vec<String>)>::new();
    let mut sources = Vec::new();

    for manifest in manifests {
        if manifest.data_source.is_none() || excluded_ids.contains(&manifest.id) {
            continue;
        }
        let item = health.get(&manifest.id);
        let fresh = snapshot_fresh(item, now_ms);
        let stale = item.is_some_and(|entry| entry.stale) || snapshot_overdue(item, now_ms);
        let failures = item.map_or(0, |entry| entry.failure_count);
        let status = if item.is_none() {
            "never-run"
        } else if item.is_some_and(|entry| entry.last_error.is_some()) {
            "error"
        } else if stale {
            "stale"
        } else {
            "ok"
        };
        totals.add(status, stale, failures, fresh);
        group_insert(
            &mut by_category,
            manifest.category.as_str().to_owned(),
            status,
            stale,
            failures,
            fresh,
        );
        group_insert(
            &mut by_family,
            source_family(&manifest.id),
            status,
            stale,
            failures,
            fresh,
        );
        if let Some(kind) = item.and_then(|entry| entry.error_kind.as_deref()) {
            let entry = error_kinds.entry(kind.to_owned()).or_default();
            entry.0 += 1;
            if entry.1.len() < 12 {
                entry.1.push(manifest.id.clone());
            }
        }
        let last_run = item.and_then(|entry| entry.last_run);
        sources.push(json!({
            "id": manifest.id.clone(),
            "name": manifest.name.clone(),
            "category": manifest.category.as_str(),
            "family": source_family(&manifest.id),
            "status": status,
            "errorKind": item.and_then(|entry| entry.error_kind.clone()),
            "lastError": item.and_then(|entry| entry.last_error.clone()),
            "lastRun": last_run,
            "ageMs": last_run.map(|timestamp| (now_ms - timestamp).max(0)),
            "failureCount": failures,
            "intervalMs": item.and_then(|entry| entry.interval_ms),
            "expectedMaxAgeMs": item.and_then(|entry| entry.expected_max_age_ms),
            "stale": stale,
        }));
    }

    let rank = |source: &Value| {
        let status = source.get("status").and_then(Value::as_str).unwrap_or("ok");
        (
            match status {
                "error" => 0,
                "stale" => 1,
                "never-run" => 2,
                _ => 3,
            },
            u64::MAX
                - source
                    .get("failureCount")
                    .and_then(Value::as_u64)
                    .unwrap_or(0),
        )
    };
    sources.sort_by_key(rank);
    let omitted_sources = sources.len().saturating_sub(300);
    sources.truncate(300);

    let group_rows = |groups: BTreeMap<String, GroupCounts>, key_name: &str| {
        groups
            .into_iter()
            .map(|(key, counts)| {
                let mut row = Map::new();
                row.insert(key_name.to_owned(), Value::String(key));
                if let Value::Object(values) = counts.finish() {
                    row.extend(values);
                }
                Value::Object(row)
            })
            .collect::<Vec<_>>()
    };

    json!({
        "generatedAt": now_ms,
        "target": {
            "availability": "active source has no current error and has reported at least once",
            "freshness": "last successful snapshot is inside the scheduler expectedMaxAgeMs window, independent of current poll status"
        },
        "totals": totals.finish(),
        "byCategory": group_rows(by_category, "category"),
        "byFamily": group_rows(by_family, "family"),
        "byErrorKind": error_kinds.into_iter().map(|(kind,(count,examples))| json!({
            "kind": kind,
            "count": count,
            "examples": examples,
        })).collect::<Vec<_>>(),
        "sources": sources,
        "omittedSources": omitted_sources,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(id: &str, category: &str) -> PluginManifest {
        serde_json::from_value(json!({
            "id": id,
            "name": id,
            "version": "0.1.0",
            "type": "data-layer",
            "format": "declarative",
            "trust": "built-in",
            "capabilities": [],
            "category": category,
            "dataSource": {"url": "https://example.com/feed", "pollInterval": 1000},
        }))
        .unwrap()
    }

    #[test]
    fn slo_rollup_counts_availability_freshness_and_error_kinds() {
        let manifests = vec![
            manifest("earth.alpha-one", "economic"),
            manifest("earth.alpha-two", "economic"),
            manifest("earth.beta-one", "maritime"),
            manifest("earth.gamma-one", "maritime"),
        ];
        let mut health = HashMap::new();
        let mut ok = SeederHealth::new("earth.alpha-one");
        ok.last_run = Some(900);
        ok.expected_max_age_ms = Some(2_000);
        health.insert("earth.alpha-one".into(), ok);
        let mut bad = SeederHealth::new("earth.alpha-two");
        bad.last_run = Some(800);
        bad.expected_max_age_ms = Some(2_000);
        bad.last_error = Some("429".into());
        bad.error_kind = Some("rate-limited".into());
        bad.failure_count = 4;
        health.insert("earth.alpha-two".into(), bad);
        let mut overdue = SeederHealth::new("earth.beta-one");
        overdue.last_run = Some(0);
        overdue.expected_max_age_ms = Some(500);
        health.insert("earth.beta-one".into(), overdue);

        let snapshot = ingest_slo_snapshot(&manifests, &health, &BTreeSet::new(), 1_000);
        assert_eq!(snapshot["totals"]["total"], 4);
        assert_eq!(snapshot["totals"]["ok"], 1);
        assert_eq!(snapshot["totals"]["error"], 1);
        assert_eq!(snapshot["totals"]["stale"], 1);
        assert_eq!(snapshot["totals"]["neverRun"], 1);
        assert_eq!(snapshot["totals"]["availabilityPct"], 50.0);
        assert_eq!(snapshot["totals"]["freshnessPct"], 50.0);
        assert_eq!(snapshot["byErrorKind"][0]["kind"], "rate-limited");
        assert_eq!(snapshot["byCategory"][0]["category"], "economic");
        assert_eq!(snapshot["sources"][0]["id"], "earth.alpha-two");
        assert_eq!(snapshot["sources"][1]["id"], "earth.beta-one");
    }

    #[test]
    fn inactive_sources_are_excluded_but_builtin_sources_remain_visible() {
        let manifests = vec![
            manifest("earth.external-inactive", "economic"),
            manifest("earthquakes", "natural-disaster"),
        ];
        let excluded = BTreeSet::from(["earth.external-inactive".to_owned()]);
        let snapshot = ingest_slo_snapshot(&manifests, &HashMap::new(), &excluded, 1_000);
        assert_eq!(snapshot["totals"]["total"], 1);
        assert_eq!(snapshot["sources"][0]["id"], "earthquakes");
    }
}
