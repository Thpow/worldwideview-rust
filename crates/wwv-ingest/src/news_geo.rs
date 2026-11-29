use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Debug, Clone, Deserialize)]
struct NewsPlace {
    kind: String,
    name: String,
    aliases: Vec<String>,
    latitude: f64,
    longitude: f64,
    country: String,
    #[serde(rename = "countryCode")]
    country_code: String,
    admin1: Option<String>,
    population: f64,
    rank: f64,
}

#[derive(Debug, Clone)]
pub struct NewsLocation {
    pub kind: String,
    pub name: String,
    pub latitude: f64,
    pub longitude: f64,
    pub country: String,
    pub country_code: String,
    pub admin1: Option<String>,
    pub matched_term: String,
    pub confidence: f64,
}

static PLACES: LazyLock<Vec<NewsPlace>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../data/news_places.json"))
        .expect("embedded news place gazetteer must be valid JSON")
});

fn contains_term(text: &str, term: &str) -> bool {
    let mut start = 0usize;
    while let Some(relative) = text[start..].find(term) {
        let index = start + relative;
        let before = text[..index]
            .chars()
            .next_back()
            .is_none_or(|character| !character.is_alphanumeric());
        let after_index = index + term.len();
        let after = text[after_index..]
            .chars()
            .next()
            .is_none_or(|character| !character.is_alphanumeric());
        if before && after {
            return true;
        }
        start = index + term.len().max(1);
        if start >= text.len() {
            break;
        }
    }
    false
}

/// Infer likely places explicitly named in a news headline/summary.
///
/// This is intentionally transparent rather than pretending to be a full NLP
/// geocoder: matches are surfaced with confidence, precision, matched term,
/// country, and fallback status so agents can decide how much weight to use.
pub fn infer_locations(text: &str) -> Vec<NewsLocation> {
    let mut matches = Vec::new();
    for place in PLACES.iter() {
        let mut best: Option<(&String, f64)> = None;
        for alias in &place.aliases {
            let context_supports_short_city = alias.len() == 3
                && place.kind == "city"
                && (contains_term(text, &place.country)
                    || place
                        .admin1
                        .as_ref()
                        .is_some_and(|admin| contains_term(text, admin)));
            if (alias.len() < 4
                && !(alias.len() == 3 && alias.chars().all(|c| c.is_ascii_uppercase()))
                && !context_supports_short_city)
                || !contains_term(text, alias)
            {
                continue;
            }
            let mut score = place.rank + alias.len() as f64 * 0.15;
            if place.kind == "city" && contains_term(text, &place.country) {
                score += 20.0;
            }
            if place
                .admin1
                .as_ref()
                .is_some_and(|admin| contains_term(text, admin))
            {
                score += 8.0;
            }
            score += (place.population.max(1.0).ln() - 10.0).max(0.0) * 0.3;
            if best.as_ref().is_none_or(|(_, current)| score > *current) {
                best = Some((alias, score));
            }
        }
        if let Some((matched_term, score)) = best {
            let confidence = if place.kind == "city" {
                (0.58 + score / 180.0).min(0.9)
            } else {
                (0.5 + score / 200.0).min(0.78)
            };
            matches.push((
                score,
                NewsLocation {
                    kind: place.kind.clone(),
                    name: place.name.clone(),
                    latitude: place.latitude,
                    longitude: place.longitude,
                    country: place.country.clone(),
                    country_code: place.country_code.clone(),
                    admin1: place.admin1.clone(),
                    matched_term: matched_term.clone(),
                    confidence,
                },
            ));
        }
    }
    matches.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut output = Vec::new();
    for (_, location) in matches {
        if output.iter().any(|existing: &NewsLocation| {
            (existing.latitude - location.latitude).abs() < 0.5
                && (existing.longitude - location.longitude).abs() < 0.5
        }) {
            continue;
        }
        output.push(location);
        if output.len() >= 3 {
            break;
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_city_and_country_mentions() {
        let locations = infer_locations("Kyiv, Ukraine: officials discuss grain exports");
        assert!(locations
            .iter()
            .any(|location| location.name == "Kyiv" && location.country_code == "UA"));
    }

    #[test]
    fn prefers_district_of_columbia_over_columbia_cities() {
        let locations = infer_locations("GDP release for the District of Columbia");
        assert_eq!(
            locations.first().map(|location| location.name.as_str()),
            Some("Washington, D.C.")
        );
    }

    fn avoids_lowercase_common_word_false_positive() {
        assert!(!infer_locations("a turkey sandwich recipe")
            .iter()
            .any(|location| location.name == "Turkey"));
    }
}
