use crate::yahoo::{entity_with_context, shared_correlation_properties, SourceContext};

#[cfg(test)]
use chrono::Timelike;
use chrono::{Datelike, NaiveDate, Utc};
use serde_json::{json, Value};
use std::collections::HashMap;
use wwv_core::GeoEntity;

fn round_bps(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn maturity_months(label: &str) -> Option<f64> {
    let parts = label.split_whitespace().collect::<Vec<_>>();
    let value = parts.first()?.parse::<f64>().ok()?;
    if label.contains("Yr") {
        Some(value * 12.0)
    } else if label.contains("Mo") || label.contains("Month") {
        Some(value)
    } else {
        None
    }
}

fn latest_row_date(row: &csv::StringRecord) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(row.get(0)?.trim(), "%m/%d/%Y").ok()
}

fn nth_sunday(year: i32, month: u32, nth: u32) -> NaiveDate {
    let mut date = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    while date.weekday() != chrono::Weekday::Sun {
        date += chrono::Duration::days(1);
    }
    date + chrono::Duration::weeks((nth - 1) as i64)
}

fn treasury_publication_time(date: NaiveDate) -> chrono::DateTime<Utc> {
    let dst_start = nth_sunday(date.year(), 3, 2);
    let dst_end = NaiveDate::from_ymd_opt(date.year(), 11, 1)
        .map(|first| {
            let mut date = first;
            while date.weekday() != chrono::Weekday::Sun {
                date += chrono::Duration::days(1);
            }
            date
        })
        .unwrap();
    let utc_hour = if date >= dst_start && date < dst_end {
        20
    } else {
        21
    };
    chrono::DateTime::<Utc>::from_naive_utc_and_offset(
        date.and_hms_opt(utc_hour, 30, 0).unwrap(),
        Utc,
    )
}

/// Parse the official US Treasury daily yield-curve CSV into the latest curve.
pub fn parse_treasury_yield_curve(
    bytes: &[u8],
    plugin_id: &str,
    context: &SourceContext,
) -> Vec<GeoEntity> {
    let mut reader = csv::Reader::from_reader(bytes);
    let Ok(headers) = reader.headers().cloned() else {
        return vec![];
    };
    let maturity_indexes = headers
        .iter()
        .enumerate()
        .skip(1)
        .filter_map(|(index, label)| {
            maturity_months(label).map(|months| (index, label.to_owned(), months))
        })
        .collect::<Vec<_>>();
    let mut latest: Option<(NaiveDate, csv::StringRecord)> = None;
    for row in reader.records().flatten() {
        let Some(date) = latest_row_date(&row) else {
            continue;
        };
        if latest
            .as_ref()
            .is_none_or(|(latest_date, _)| date > *latest_date)
        {
            latest = Some((date, row));
        }
    }
    let Some((date, row)) = latest else {
        return vec![];
    };
    let points = maturity_indexes
        .iter()
        .filter_map(|(index, label, months)| {
            row.get(*index)
                .and_then(|value| value.trim().parse::<f64>().ok())
                .map(|yield_pct| {
                    json!({
                        "label": label,
                        "maturityMonths": months,
                        "yieldPct": yield_pct,
                    })
                })
        })
        .collect::<Vec<_>>();
    if points.len() < 5 {
        return vec![];
    }
    let yield_for = |label: &str| {
        points.iter().find_map(|point| {
            (point.get("label").and_then(Value::as_str) == Some(label))
                .then(|| point.get("yieldPct").and_then(Value::as_f64))
                .flatten()
        })
    };
    let two_year = yield_for("2 Yr");
    let ten_year = yield_for("10 Yr");
    let thirty_year = yield_for("30 Yr");
    let three_month = yield_for("3 Mo");
    let spread_10y2y = ten_year
        .zip(two_year)
        .map(|(ten, two)| round_bps((ten - two) * 100.0));
    let spread_30y3m = thirty_year
        .zip(three_month)
        .map(|(long, short)| round_bps((long - short) * 100.0));
    let curve_shape = spread_10y2y.map(|spread| {
        if spread < -5.0 {
            "inverted"
        } else if spread < 25.0 {
            "flat"
        } else {
            "normal"
        }
    });
    let timestamp = treasury_publication_time(date);
    let mut entity = entity_with_context(
        format!("yield-curve-{date}"),
        plugin_id,
        context,
        timestamp,
        "US Treasury yield curve".into(),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("sovereign-rates-yield-curve"));
    properties.insert("reportDate".into(), json!(date.to_string()));
    properties.insert("curvePoints".into(), json!(points));
    properties.insert(
        "yield2yPct".into(),
        two_year.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "yield10yPct".into(),
        ten_year.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "yield30yPct".into(),
        thirty_year.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "spread10y2yBps".into(),
        spread_10y2y.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "spread30y3mBps".into(),
        spread_30y3m.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert(
        "curveShape".into(),
        curve_shape.map(Value::from).unwrap_or(Value::Null),
    );
    properties.insert("timestampMeaning".into(), json!("Approximate same-day Treasury publication time (about 4:30pm US Eastern); the authoritative observation date is reportDate."));
    properties.insert(
        "keyLevels".into(),
        json!([
            {"type":"policy-sensitive-front-end","label":"2Y yield","value":two_year},
            {"type":"global-duration-benchmark","label":"10Y yield","value":ten_year},
            {"type":"long-duration-benchmark","label":"30Y yield","value":thirty_year},
        ]),
    );
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias":"MSA",
        "scope":"Treasury yield curve",
        "curveShape":curve_shape,
        "spread10y2yBps":spread_10y2y,
        "spread30y3mBps":spread_30y3m,
        "interpretation":"Curve shape and benchmark yields are macro market-structure inputs; they are not intraday execution prices."
    }));
    if let Some(keys) = properties
        .get("correlationKeys")
        .and_then(Value::as_array)
        .cloned()
    {
        let mut keys = keys;
        keys.push(json!("rates:treasury"));
        keys.push(json!("theme:yield-curve"));
        properties.insert("correlationKeys".into(), json!(keys));
    }
    entity.properties = properties;
    vec![entity]
}

fn json_text(row: &Value, key: &str) -> Option<String> {
    row.get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty() && *value != "null")
        .map(str::to_owned)
}

fn json_number(row: &Value, key: &str) -> Option<f64> {
    json_text(row, key).and_then(|value| value.parse::<f64>().ok())
}

fn json_date(row: &Value, key: &str) -> Option<NaiveDate> {
    json_text(row, key).and_then(|value| NaiveDate::parse_from_str(&value, "%Y-%m-%d").ok())
}

fn eastern_auction_time(date: NaiveDate, closing_time: Option<String>) -> chrono::DateTime<Utc> {
    let dst_start = nth_sunday(date.year(), 3, 2);
    let dst_end = {
        let mut date = NaiveDate::from_ymd_opt(date.year(), 11, 1).unwrap();
        while date.weekday() != chrono::Weekday::Sun {
            date += chrono::Duration::days(1);
        }
        date
    };
    let eastern_offset_hours = if date >= dst_start && date < dst_end {
        -4
    } else {
        -5
    };
    let (mut hour, minute) = closing_time
        .as_deref()
        .and_then(|value| {
            let mut parts = value.split_whitespace();
            let time = parts.next()?;
            let meridiem = parts.next().unwrap_or("PM");
            let mut hm = time.split(':');
            let hour = hm.next()?.parse::<u32>().ok()?;
            let minute = hm.next().unwrap_or("0").parse::<u32>().ok()?;
            Some((hour, minute, meridiem.eq_ignore_ascii_case("PM")))
        })
        .map(|(hour, minute, pm)| {
            let hour = if pm && hour < 12 {
                hour + 12
            } else if !pm && hour == 12 {
                0
            } else {
                hour
            };
            (hour, minute)
        })
        .unwrap_or((13, 0));
    hour = (hour as i32 - eastern_offset_hours) as u32;
    chrono::DateTime::<Utc>::from_naive_utc_and_offset(
        date.and_hms_opt(hour, minute, 0).unwrap(),
        Utc,
    )
}

fn dollar_billions(value: Option<f64>) -> Option<f64> {
    value.map(|value| (value / 1_000_000_000.0 * 100.0).round() / 100.0)
}

fn accepted_share(component: Option<f64>, total: Option<f64>) -> Option<f64> {
    component
        .zip(total)
        .filter(|(_, total)| *total > 0.0)
        .map(|(component, total)| (component / total * 10_000.0).round() / 100.0)
}

/// Parse Treasury FiscalData auction query rows into auction-demand and rates-market
/// structure entities. Rows without published results remain explicit scheduled/pending
/// auctions rather than silently looking like completed demand observations.
pub fn parse_treasury_auctions(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
    limit: usize,
) -> Vec<GeoEntity> {
    let Some(rows) = payload.get("data").and_then(Value::as_array) else {
        return vec![];
    };
    rows.iter()
        .take(limit)
        .filter_map(|row| {
            let cusip = json_text(row, "cusip")?;
            let security_type = json_text(row, "security_type").unwrap_or_else(|| "Treasury".into());
            let security_term = json_text(row, "security_term").unwrap_or_else(|| "security".into());
            let auction_date = json_date(row, "auction_date")?;
            let closing_time = json_text(row, "closing_time_comp");
            let timestamp = eastern_auction_time(auction_date, closing_time.clone());
            let high_yield = json_number(row, "high_yield");
            let average_yield = json_number(row, "avg_med_yield");
            let high_investment = json_number(row, "high_investment_rate");
            let average_investment = json_number(row, "avg_med_investment_rate");
            let high_discount = json_number(row, "high_discnt_rate");
            let average_discount = json_number(row, "avg_med_discnt_rate");
            let high_rate = high_yield.or(high_investment).or(high_discount);
            let average_rate = average_yield.or(average_investment).or(average_discount);
            let bid_to_cover = json_number(row, "bid_to_cover_ratio");
            let total_tendered = json_number(row, "total_tendered");
            let total_accepted = json_number(row, "total_accepted");
            let competitive_accepted = json_number(row, "comp_accepted");
            let indirect_accepted = json_number(row, "indirect_bidder_accepted");
            let direct_accepted = json_number(row, "direct_bidder_accepted");
            let dealer_accepted = json_number(row, "primary_dealer_accepted");
            let completed = bid_to_cover.is_some() || high_rate.is_some();
            let status = if completed { "results-published" } else { "scheduled-or-pending-results" };
            let high_price = json_number(row, "high_price").or_else(|| json_number(row, "price_per100"));
            let average_price = json_number(row, "avg_med_price");
            let interest_rate = json_number(row, "int_rate");
            let high_minus_average_bps = high_rate.zip(average_rate).map(|(high, average)| {
                ((high - average) * 10_000.0).round() / 100.0
            });
            let label = format!("{security_term} Treasury {security_type} auction");
            let mut entity = entity_with_context(
                format!("auction-{cusip}-{auction_date}"),
                plugin_id,
                context,
                timestamp,
                label,
            );
            let mut properties = shared_correlation_properties(context);
            properties.insert("newsCategory".into(), json!("treasury-auction"));
            properties.insert("auctionStatus".into(), json!(status));
            properties.insert("cusip".into(), json!(cusip));
            properties.insert("securityType".into(), json!(security_type));
            properties.insert("securityTerm".into(), json!(security_term));
            properties.insert("auctionDate".into(), json!(auction_date.to_string()));
            properties.insert("issueDate".into(), json!(json_date(row, "issue_date").map(|date| date.to_string())));
            properties.insert("maturityDate".into(), json!(json_date(row, "maturity_date").or_else(|| json_date(row, "mat_date")).map(|date| date.to_string())));
            properties.insert("announcementDate".into(), json!(json_date(row, "announcemt_date").map(|date| date.to_string())));
            properties.insert("auctionFormat".into(), json!(json_text(row, "auction_format")));
            properties.insert("closingTimeEastern".into(), json!(closing_time));
            properties.insert("reopening".into(), json!(json_text(row, "reopening")));
            properties.insert("highYieldPct".into(), json!(high_yield));
            properties.insert("highInvestmentRatePct".into(), json!(high_investment));
            properties.insert("highDiscountRatePct".into(), json!(high_discount));
            properties.insert("averageMedianYieldPct".into(), json!(average_yield));
            properties.insert("highPricePer100".into(), json!(high_price));
            properties.insert("averageMedianPricePer100".into(), json!(average_price));
            properties.insert("couponRatePct".into(), json!(interest_rate));
            properties.insert("bidToCoverRatio".into(), json!(bid_to_cover));
            properties.insert("offeringAmountBillions".into(), json!(dollar_billions(json_number(row, "offering_amt"))));
            properties.insert("totalTenderedBillions".into(), json!(dollar_billions(total_tendered)));
            properties.insert("totalAcceptedBillions".into(), json!(dollar_billions(total_accepted)));
            properties.insert("competitiveAcceptedBillions".into(), json!(dollar_billions(competitive_accepted)));
            properties.insert("indirectAcceptedBillions".into(), json!(dollar_billions(indirect_accepted)));
            properties.insert("directAcceptedBillions".into(), json!(dollar_billions(direct_accepted)));
            properties.insert("primaryDealerAcceptedBillions".into(), json!(dollar_billions(dealer_accepted)));
            properties.insert("indirectSharePct".into(), json!(accepted_share(indirect_accepted, competitive_accepted)));
            properties.insert("directSharePct".into(), json!(accepted_share(direct_accepted, competitive_accepted)));
            properties.insert("primaryDealerSharePct".into(), json!(accepted_share(dealer_accepted, competitive_accepted)));
            properties.insert("highMinusAverageMedianBps".into(), json!(high_minus_average_bps));
            properties.insert("keyLevels".into(), json!([
                {"type":"auction-high-rate","label":"High yield/rate","value":high_rate},
                {"type":"auction-average-rate","label":"Average/median yield/rate","value":average_rate},
                {"type":"auction-price","label":"High price per 100","value":high_price},
                {"type":"demand-ratio","label":"Bid-to-cover","value":bid_to_cover},
            ]));
            properties.insert("marketStructureAnalysis".into(), json!({
                "alias":"MSA",
                "scope":"Treasury auction demand",
                "auctionStatus":status,
                "bidToCoverRatio":bid_to_cover,
                "indirectSharePct":accepted_share(indirect_accepted, competitive_accepted),
                "directSharePct":accepted_share(direct_accepted, competitive_accepted),
                "primaryDealerSharePct":accepted_share(dealer_accepted, competitive_accepted),
                "highMinusAverageMedianBps":high_minus_average_bps,
                "interpretation":"Auction demand statistics are structural rates-market inputs. highMinusAverageMedianBps compares published high and average/median rates; it is not a substitute for a when-issued tail."
            }));
            properties.insert("timestampMeaning".into(), json!("Approximate competitive-auction closing time in US Eastern time converted to UTC; scheduled rows may not yet have results."));
            if let Some(keys) = properties.get("correlationKeys").and_then(Value::as_array).cloned() {
                let mut keys = keys;
                keys.push(json!("rates:treasury-auctions"));
                keys.push(json!(format!("security-type:{}", security_type.to_ascii_lowercase())));
                keys.push(json!(format!("security-term:{}", security_term.to_ascii_lowercase().replace(' ', "-"))));
                properties.insert("correlationKeys".into(), json!(keys));
            }
            entity.properties = properties;
            Some(entity)
        })
        .collect()
}

fn million_billions(value: Option<f64>) -> Option<f64> {
    value.map(|value| (value / 1000.0 * 100.0).round() / 100.0)
}

fn round2(value: Option<f64>) -> Option<f64> {
    value.map(|value| (value * 100.0).round() / 100.0)
}

/// Parse Daily Treasury Statement operating cash rows into TGA liquidity injection/drain state.
pub fn parse_treasury_tga_liquidity(
    payload: &Value,
    plugin_id: &str,
    context: &SourceContext,
) -> Vec<GeoEntity> {
    let Some(rows) = payload.get("data").and_then(Value::as_array) else {
        return vec![];
    };
    let mut dates = std::collections::BTreeMap::<NaiveDate, HashMap<String, &Value>>::new();
    for row in rows {
        let Some(date) = json_date(row, "record_date") else {
            continue;
        };
        let Some(account_type) = json_text(row, "account_type") else {
            continue;
        };
        dates.entry(date).or_default().insert(account_type, row);
    }
    let ordered = dates.keys().copied().collect::<Vec<_>>();
    let Some(latest_date) = ordered.last().copied() else {
        return vec![];
    };
    let Some(latest) = dates.get(&latest_date) else {
        return vec![];
    };
    let Some(opening_row) = latest.get("Treasury General Account (TGA) Opening Balance") else {
        return vec![];
    };
    let Some(closing_row) = latest.get("Treasury General Account (TGA) Closing Balance") else {
        return vec![];
    };
    let deposits_row = latest.get("Total TGA Deposits (Table II)");
    let withdrawals_row = latest.get("Total TGA Withdrawals (Table II) (-)");
    let millions = |row: Option<&&Value>, key: &str| row.and_then(|row| json_number(row, key));
    let opening = million_billions(millions(Some(opening_row), "open_today_bal"));
    let closing = million_billions(millions(Some(closing_row), "open_today_bal"));
    let deposits = million_billions(millions(deposits_row, "open_today_bal"));
    let withdrawals = million_billions(millions(withdrawals_row, "open_today_bal"));
    let deposits_mtd = million_billions(millions(deposits_row, "open_month_bal"));
    let withdrawals_mtd = million_billions(millions(withdrawals_row, "open_month_bal"));
    let month_opening = million_billions(millions(Some(opening_row), "open_month_bal"));
    let fiscal_year_opening = million_billions(millions(Some(opening_row), "open_fiscal_year_bal"));
    let tga_change = opening
        .zip(closing)
        .map(|(opening, closing)| closing - opening);
    let flow_net_withdrawals = deposits
        .zip(withdrawals)
        .map(|(deposits, withdrawals)| withdrawals - deposits);
    let mtd_net_withdrawals = deposits_mtd
        .zip(withdrawals_mtd)
        .map(|(deposits, withdrawals)| withdrawals - deposits);
    let month_change = month_opening
        .zip(closing)
        .map(|(opening, closing)| closing - opening);
    let fiscal_year_change = fiscal_year_opening
        .zip(closing)
        .map(|(opening, closing)| closing - opening);
    let five_day_back_closing = ordered
        .len()
        .checked_sub(5)
        .and_then(|index| ordered.get(index))
        .and_then(|date| dates.get(date))
        .and_then(|rows| rows.get("Treasury General Account (TGA) Closing Balance"))
        .and_then(|row| million_billions(json_number(row, "open_today_bal")));
    let five_day_change = five_day_back_closing
        .zip(closing)
        .map(|(previous, closing)| closing - previous);
    let state = if tga_change.is_some_and(|change| change <= -10.0) {
        "large-tga-liquidity-injection"
    } else if tga_change.is_some_and(|change| change >= 10.0) {
        "large-tga-liquidity-drain"
    } else if tga_change.is_some_and(|change| change < 0.0) {
        "tga-liquidity-injection"
    } else if tga_change.is_some_and(|change| change > 0.0) {
        "tga-liquidity-drain"
    } else {
        "stable-tga-liquidity"
    };
    let timestamp = latest_date
        .and_hms_opt(0, 0, 0)
        .map(|naive| chrono::DateTime::<Utc>::from_naive_utc_and_offset(naive, Utc))
        .unwrap_or_else(Utc::now);
    let mut entity = entity_with_context(
        "treasury-tga-liquidity".to_owned(),
        plugin_id,
        context,
        timestamp,
        "US Treasury TGA Liquidity".to_owned(),
    );
    let mut properties = shared_correlation_properties(context);
    properties.insert("newsCategory".into(), json!("treasury-liquidity"));
    properties.insert(
        "market".into(),
        json!("US Treasury Daily Statement operating cash balance"),
    );
    properties.insert("recordDate".into(), json!(latest_date.to_string()));
    properties.insert("openingBalanceBillions".into(), json!(opening));
    properties.insert("closingBalanceBillions".into(), json!(closing));
    properties.insert("tgaChangeBillions".into(), json!(round2(tga_change)));
    properties.insert("depositsBillions".into(), json!(deposits));
    properties.insert("withdrawalsBillions".into(), json!(withdrawals));
    properties.insert(
        "netWithdrawalsBillions".into(),
        json!(round2(flow_net_withdrawals)),
    );
    properties.insert("depositsMonthToDateBillions".into(), json!(deposits_mtd));
    properties.insert(
        "withdrawalsMonthToDateBillions".into(),
        json!(withdrawals_mtd),
    );
    properties.insert(
        "netWithdrawalsMonthToDateBillions".into(),
        json!(round2(mtd_net_withdrawals)),
    );
    properties.insert("monthOpeningBalanceBillions".into(), json!(month_opening));
    properties.insert(
        "fiscalYearOpeningBalanceBillions".into(),
        json!(fiscal_year_opening),
    );
    properties.insert(
        "monthToDateChangeBillions".into(),
        json!(round2(month_change)),
    );
    properties.insert(
        "fiscalYearToDateChangeBillions".into(),
        json!(round2(fiscal_year_change)),
    );
    properties.insert(
        "fiveDayChangeBillions".into(),
        json!(round2(five_day_change)),
    );
    properties.insert("liquidityState".into(), json!(state));
    properties.insert("keyLevels".into(), json!([
        {"type":"closing-balance","label":"Latest TGA closing balance","value":closing,"unit":"USD billions"},
        {"type":"opening-balance","label":"Latest TGA opening balance","value":opening,"unit":"USD billions"},
        {"type":"month-opening-balance","label":"Month-opening TGA balance","value":month_opening,"unit":"USD billions"},
        {"type":"fiscal-year-opening-balance","label":"Fiscal-year-opening TGA balance","value":fiscal_year_opening,"unit":"USD billions"}
    ]));
    properties.insert("marketStructureAnalysis".into(), json!({
        "alias":"MSA",
        "scope":"official Daily Treasury Statement operating cash balance",
        "trendState":state,
        "supportLevel":month_opening,
        "resistanceLevel":closing,
        "tgaChangeBillions":round2(tga_change),
        "fiveDayChangeBillions":round2(five_day_change),
        "netWithdrawalsMonthToDateBillions":round2(mtd_net_withdrawals),
        "interpretation":"A falling TGA generally injects liquidity into the banking system, while a rising TGA drains cash that would otherwise support bank reserves, repo, Treasuries, credit, equities, and crypto."
    }));
    properties.insert("timestampMeaning".into(), json!("Entity timestamps use the official Daily Treasury Statement record date at 00:00 UTC rather than the afternoon publication time."));
    properties.insert("locationType".into(), json!("treasury-liquidity"));
    properties.insert("isEventLocation".into(), json!(false));
    properties.insert(
        "correlationKeys".into(),
        json!([
            "rates",
            "liquidity",
            "treasury",
            "tga",
            "money-markets",
            "central-banks"
        ]),
    );
    properties.insert(
        "relatedLayers".into(),
        json!([
            "earth.nyfed-reference-rates",
            "earth.nyfed-reverse-repo-operations",
            "earth.nyfed-soma-holdings",
            "earth.treasury-yield-curve",
            "earth.treasury-bill-auctions"
        ]),
    );
    entity.properties = properties;
    vec![entity]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_latest_treasury_curve() {
        let csv =
            b"Date,\"3 Mo\",\"1 Yr\",\"2 Yr\",\"10 Yr\",\"30 Yr\"\n11/25/2026,3.0,3.5,4.0,4.5,5.0\n11/26/2026,3.1,3.6,4.1,4.4,5.1\n";
        let context = SourceContext {
            latitude: 38.0,
            longitude: -77.0,
            anchor_label: "Treasury".into(),
            theme: "treasuries".into(),
            asset_class: "rates".into(),
            keywords: vec![],
            related_layers: vec![],
        };
        let entities = parse_treasury_yield_curve(csv, "test.treasury", &context);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].properties["yield10yPct"], json!(4.4));
        assert_eq!(entities[0].properties["spread10y2yBps"], json!(30.0));
    }

    #[test]
    fn timestamps_use_second_sunday_dst_start() {
        assert_eq!(
            treasury_publication_time(NaiveDate::from_ymd_opt(2026, 3, 1).unwrap()).hour(),
            21
        );
        assert_eq!(
            treasury_publication_time(NaiveDate::from_ymd_opt(2026, 3, 15).unwrap()).hour(),
            20
        );
    }

    #[test]
    fn parses_treasury_auction_demand() {
        let payload = json!({"data":[{
            "cusip":"91282CRF0",
            "security_type":"Note",
            "security_term":"9-Year 10-Month",
            "auction_date":"2026-10-07",
            "issue_date":"2026-10-15",
            "maturity_date":"2036-08-15",
            "closing_time_comp":"01:00 PM",
            "high_yield":"5.3000",
            "avg_med_yield":"5.255000",
            "bid_to_cover_ratio":"2.770000",
            "offering_amt":"39000000000",
            "total_tendered":"107000000000",
            "total_accepted":"39926321900",
            "comp_accepted":"38665438000",
            "indirect_bidder_accepted":"31063238000",
            "direct_bidder_accepted":"2000000000",
            "primary_dealer_accepted":"5602200000"
        }]});
        let context = SourceContext {
            latitude: 38.895,
            longitude: -77.036,
            anchor_label: "US Treasury".into(),
            theme: "treasury-auctions".into(),
            asset_class: "rates".into(),
            keywords: vec![],
            related_layers: vec![],
        };
        let entities = parse_treasury_auctions(&payload, "test.auctions", &context, 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(
            entities[0].properties["auctionStatus"],
            json!("results-published")
        );
        assert_eq!(entities[0].properties["bidToCoverRatio"], json!(2.77));
        assert_eq!(
            entities[0].properties["highMinusAverageMedianBps"],
            json!(4.5)
        );
        assert!(entities[0].properties["indirectSharePct"].as_f64().unwrap() > 80.0);
    }

    #[test]
    fn parses_tga_liquidity_injection() {
        let rows = [
            (
                "Treasury General Account (TGA) Opening Balance",
                "958390",
                "951593",
                "984046",
                "1",
            ),
            (
                "Total TGA Deposits (Table II)",
                "22637",
                "2970657",
                "6417981",
                "2",
            ),
            (
                "Total TGA Withdrawals (Table II) (-)",
                "57464",
                "2998686",
                "6478463",
                "3",
            ),
            (
                "Treasury General Account (TGA) Closing Balance",
                "923563",
                "923563",
                "923563",
                "4",
            ),
        ]
        .iter()
        .map(|(account_type, today, month, fiscal_year, line)| {
            json!({
                "record_date":"2026-11-25",
                "account_type":account_type,
                "close_today_bal":"null",
                "open_today_bal":today,
                "open_month_bal":month,
                "open_fiscal_year_bal":fiscal_year,
                "src_line_nbr":line
            })
        })
        .collect::<Vec<_>>();
        let payload = json!({"data":rows});
        let context = SourceContext {
            latitude: 38.895,
            longitude: -77.036,
            anchor_label: "US Treasury".into(),
            theme: "treasury-liquidity".into(),
            asset_class: "rates".into(),
            keywords: vec![],
            related_layers: vec![],
        };
        let entities = parse_treasury_tga_liquidity(&payload, "test.tga", &context);
        assert_eq!(entities.len(), 1);
        assert_eq!(
            entities[0].properties["closingBalanceBillions"],
            json!(923.56)
        );
        assert_eq!(entities[0].properties["tgaChangeBillions"], json!(-34.83));
        assert_eq!(
            entities[0].properties["liquidityState"],
            json!("large-tga-liquidity-injection")
        );
    }
}
