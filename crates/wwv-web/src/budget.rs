//! Direct Rust translation of upstream deterministic per-layer entity budgets.

use serde_json::Value;
use std::collections::BTreeMap;
use wwv_core::GeoEntity;

pub const DEFAULT_LAYER_ENTITY_BUDGET: usize = 5_000;

#[derive(Debug, Clone, PartialEq)]
pub struct BudgetResult {
    pub kept: Vec<GeoEntity>,
    pub budget_exceeded: bool,
    pub total_count: usize,
    pub budget_cap: usize,
}

/// FNV-1a over UTF-16 code units, matching JavaScript `charCodeAt` semantics.
pub fn hash_id(id: &str) -> f64 {
    let mut hash = 0x811c9dc5u32;
    for unit in id.encode_utf16() {
        hash ^= u32::from(unit);
        hash = hash.wrapping_mul(0x01000193);
    }
    f64::from(hash) / 0x100000000u64 as f64
}

pub fn apply_entity_budget(entities: Vec<GeoEntity>, budget: usize) -> BudgetResult {
    let total_count = entities.len();
    let budget_cap = if budget > 0 {
        budget
    } else {
        DEFAULT_LAYER_ENTITY_BUDGET
    };
    if total_count <= budget_cap {
        return BudgetResult {
            kept: entities,
            budget_exceeded: false,
            total_count,
            budget_cap,
        };
    }

    let scores = entities
        .iter()
        .map(|entity| hash_id(&entity.id))
        .collect::<Vec<_>>();
    let mut sorted = scores.clone();
    sorted.sort_by(f64::total_cmp);
    let threshold = sorted[budget_cap - 1];

    // Preserve original feed order while admitting the lowest deterministic
    // scores. This implements the upstream documented invariant; a strict
    // less-than pass followed by threshold backfill would append threshold
    // collisions out of order.
    let mut kept = Vec::with_capacity(budget_cap);
    for (entity, score) in entities.iter().zip(&scores) {
        if kept.len() >= budget_cap {
            break;
        }
        if *score <= threshold {
            kept.push(entity.clone());
        }
    }

    BudgetResult {
        kept,
        budget_exceeded: true,
        total_count,
        budget_cap,
    }
}

pub fn resolve_layer_budget(
    plugin_id: &str,
    plugin_settings: &BTreeMap<String, serde_json::Map<String, Value>>,
    default_budget: usize,
) -> usize {
    plugin_settings
        .get(plugin_id)
        .and_then(|settings| settings.get("entityBudget"))
        .and_then(Value::as_f64)
        .filter(|budget| budget.is_finite() && *budget > 0.0)
        .map(|budget| budget.floor() as usize)
        .unwrap_or(if default_budget > 0 {
            default_budget
        } else {
            DEFAULT_LAYER_ENTITY_BUDGET
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::DateTime;

    fn entity(id: &str) -> GeoEntity {
        GeoEntity::new(
            id,
            "test",
            0.0,
            0.0,
            DateTime::from_timestamp(0, 0).unwrap(),
        )
    }

    fn entities(count: usize) -> Vec<GeoEntity> {
        (0..count)
            .map(|index| entity(&format!("entity-{index}")))
            .collect()
    }

    #[test]
    fn deterministic_thinning_is_order_independent() {
        let forward = entities(300);
        let mut reversed = forward.clone();
        reversed.reverse();
        let mut a = apply_entity_budget(forward, 100)
            .kept
            .iter()
            .map(|entity| entity.id.clone())
            .collect::<Vec<_>>();
        let mut b = apply_entity_budget(reversed, 100)
            .kept
            .iter()
            .map(|entity| entity.id.clone())
            .collect::<Vec<_>>();
        a.sort();
        b.sort();
        assert_eq!(a, b);
        assert_eq!(a.len(), 100);
    }

    #[test]
    fn keeps_tail_members_and_feed_order() {
        let input = entities(1_000);
        let result = apply_entity_budget(input.clone(), 100);
        assert!(input[900..]
            .iter()
            .any(|tail| result.kept.iter().any(|kept| kept.id == tail.id)));
        let positions = result
            .kept
            .iter()
            .map(|kept| {
                input
                    .iter()
                    .position(|entity| entity.id == kept.id)
                    .unwrap()
            })
            .collect::<Vec<_>>();
        let mut sorted = positions.clone();
        sorted.sort_unstable();
        assert_eq!(positions, sorted);
    }
}
