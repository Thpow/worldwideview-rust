use crate::aemo::{parse_aemo_dispatchis, parse_aemo_predispatch, parse_aemo_tradingis};
use crate::bitfinex::parse_bitfinex_spot_liquidity;
use crate::bitget::parse_bitget_futures_positioning;
use crate::bitstamp::parse_bitstamp_spot_liquidity;
use crate::bls::parse_bls_series;
use crate::caiso::{
    parse_caiso_fuel_mix, parse_caiso_lmp, parse_caiso_net_demand, parse_caiso_ra_capacity,
};
use crate::cboe::parse_cboe_daily_options_statistics;
use crate::cboe_volatility::parse_cboe_volatility;
use crate::cftc::{parse_cftc_cot, parse_cftc_socrata};
use crate::clinicaltrials::parse_clinicaltrials;
use crate::coinbase::parse_coinbase_spot_liquidity;
use crate::coingecko::parse_coingecko_derivatives_positioning;
use crate::crypto_sentiment::parse_crypto_sentiment_positioning;
use crate::dol_claims::parse_dol_weekly_claims;
use crate::dwell::parse_dwell_series;
use crate::ecb_sdw::parse_ecb_sdw_series;
use crate::edgeornot::{parse_edge_crypto_liquidations, parse_edge_funding_arbitrage};
use crate::eia_weekly::{parse_eia_weekly_gas_storage, parse_eia_weekly_petroleum};
use crate::elexon::{
    parse_elexon_generation_mix, parse_elexon_market_index, parse_elexon_system_prices,
};
use crate::energy::{parse_eia_natgas_storage, parse_eia_wpsr_table};
use crate::ercot::{
    parse_ercot_ancillary_services, parse_ercot_dc_tie_flows, parse_ercot_fuel_mix,
    parse_ercot_realtime_prices, parse_ercot_supply_demand, parse_ercot_system_demand,
};
use crate::faa::parse_faa_airport_events;
use crate::federal_register::parse_federal_register;
use crate::finra::parse_finra_short_volume;
use crate::forexfactory::parse_forexfactory_calendar;
use crate::fred::parse_fred_series;
use crate::gateio::parse_gateio_futures_positioning;
use crate::gdelt::parse_gdelt_events;
use crate::hormuz::parse_hormuz_crossings;
use crate::htx::parse_htx_futures_positioning;
use crate::ieso::{
    parse_ieso_adequacy, parse_ieso_da_intertie_lmp, parse_ieso_da_zonal_price,
    parse_ieso_fuel_mix, parse_ieso_intertie_flows, parse_ieso_rt_intertie_lmp,
    parse_ieso_rt_intertie_or_lmp, parse_ieso_variable_generation_forecast,
    parse_ieso_zonal_prices,
};
use crate::isone::{
    parse_isone_dart_lmp, parse_isone_dayahead_demand, parse_isone_dayahead_lmp,
    parse_isone_dispatch_fuel_mix, parse_isone_fiveminute_lmp, parse_isone_fiveminute_system_load,
    parse_isone_hourly_system_demand, parse_isone_reliability_load_forecast,
    parse_isone_single_source_contingency, parse_isone_transfer_capability,
    parse_isone_transmission_outages, parse_isone_zonal_load,
};
use crate::kalshi::parse_kalshi_markets;
use crate::kucoin::parse_kucoin_futures_positioning;
use crate::maritime_chokepoint::parse_maritime_chokepoint;
use crate::market_microstructure::{
    parse_coinbase_orderbook, parse_deribit_futures_term_structure, parse_deribit_options,
    parse_deribit_orderbook_depth, parse_deribit_perpetual, parse_deribit_volatility_index,
    parse_ecb_fx, parse_kraken_orderbook, parse_kraken_perpetuals, parse_okx_options_greeks,
    parse_okx_swap_liquidity,
};
use crate::metno_weather::parse_metno_weather;
use crate::mexc::parse_mexc_futures_positioning;
use crate::miso::parse_miso_hub_prices;
use crate::miso_ace::parse_miso_area_control_error;
use crate::miso_ancillary::parse_miso_ancillary_prices;
use crate::miso_constraints::parse_miso_binding_constraints;
use crate::miso_generation::parse_miso_generation_mix;
use crate::miso_interchange::parse_miso_scheduled_interchange;
use crate::miso_load::parse_miso_realtime_load;
use crate::miso_outages::parse_miso_generation_outages;
use crate::miso_regional_transfer::parse_miso_regional_transfer;
use crate::miso_renewables::parse_miso_renewables;
use crate::miso_reserve_margin::parse_miso_reserve_margin;
use crate::nasdaq::{parse_nasdaq_calendar, parse_nasdaq_trader_rss};
use crate::ndbc_realtime::parse_ndbc_realtime;
use crate::news::parse_news_rss;
use crate::noaa_coops::parse_noaa_coops;
use crate::nyfed::{
    parse_nyfed_reference_rates, parse_nyfed_reverse_repo, parse_nyfed_soma_holdings,
};
use crate::nyiso::{parse_nyiso_fuel_mix, parse_nyiso_lbmp, parse_nyiso_load_forecast};
use crate::openfda_enforcement::parse_openfda_enforcement;
use crate::openfda_regulatory::parse_openfda_regulatory;
use crate::openmeteo::parse_nws_weather;
use crate::polymarket::parse_polymarket_markets;
use crate::sec_company::parse_sec_company_facts;
use crate::sec_edgar::{parse_sec_company_filings, parse_sec_current_filings_atom};
use crate::sec_ftd::parse_sec_fails_to_deliver;
use crate::space_weather::parse_space_weather;
use crate::spdr_holdings::parse_spdr_etf_holdings;
use crate::spp::parse_spp_realtime_prices;
use crate::support::{
    parse_auto_csv, parse_csv_records, parse_json_bytes, BytesParser, CsvRecordMapping, HttpSource,
    JsonRecordMapping,
};
use crate::tradingview_calendar::parse_tradingview_economic_calendar;
use crate::treasury::{
    parse_treasury_auctions, parse_treasury_tga_liquidity, parse_treasury_yield_curve,
};
use crate::treasury_fiscal::parse_treasury_fiscal;
use crate::worldbank::{parse_worldbank_indicators, parse_worldbank_news, WorldBankIndicatorSpec};
use crate::xml_feeds::{
    parse_gdacs_rss, parse_georss, parse_gml_features, parse_kml, parse_ndbc_stations,
    parse_unesco_world_heritage,
};
use crate::yahoo::{
    context_from_metadata, parse_yahoo_chart_levels, parse_yahoo_intraday_momentum,
    parse_yahoo_news, parse_yahoo_options_chain, parse_yahoo_premarket_momentum,
};
use crate::{EntitySource, IngestError};
use serde_json::Value;
use std::ffi::OsStr;
use std::fs;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tracing::{debug, warn};
use wwv_core::PluginManifest;

#[derive(Clone)]
pub struct ExternalSource {
    pub source: Arc<HttpSource>,
    pub interval: Duration,
    pub package_path: PathBuf,
}

fn interpolate_env(raw: &str, secrets: &mut Vec<String>) -> Result<String, String> {
    let mut output = String::new();
    let mut rest = raw;
    while let Some(start) = rest.find("${") {
        output.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let Some(end) = after.find('}') else {
            return Err("unterminated ${VAR} reference".into());
        };
        let name = &after[..end];
        let value =
            std::env::var(name).map_err(|_| format!("missing environment variable {name}"))?;
        secrets.push(value.clone());
        output.push_str(&value);
        rest = &after[end + 1..];
    }
    output.push_str(rest);
    Ok(output)
}

fn field_mapping(
    mapping: &wwv_core::FieldMapping,
    array_path: Option<String>,
) -> JsonRecordMapping {
    JsonRecordMapping {
        array_path: array_path.map(Into::into),
        id: mapping.id.clone().into(),
        latitude: mapping.latitude.clone().into(),
        longitude: mapping.longitude.clone().into(),
        label: mapping.label.clone().map(Into::into),
        timestamp: mapping.timestamp.clone().map(Into::into),
        altitude: mapping.altitude.clone().map(Into::into),
        heading: mapping.heading.clone().map(Into::into),
        speed: mapping.speed.clone().map(Into::into),
        properties: mapping
            .properties
            .iter()
            .map(|(output_name, path)| (output_name.clone().into(), path.clone().into()))
            .collect(),
        limit: 5_000,
    }
}

fn decode_xml_bytes(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => bytes.iter().map(|byte| *byte as char).collect(),
    }
}

pub(crate) fn extract_archive_bytes(
    bytes: &[u8],
    extensions: &[&str],
    archive_kind: &str,
) -> Result<Vec<u8>, IngestError> {
    if !bytes.starts_with(b"PK\x03\x04") {
        return Ok(bytes.to_vec());
    }
    let cursor = Cursor::new(bytes);
    let mut archive = zip::ZipArchive::new(cursor).map_err(|error| {
        IngestError::Malformed(format!("invalid {archive_kind} archive: {error}"))
    })?;
    for extension in extensions {
        for index in 0..archive.len() {
            let file = archive.by_index(index).map_err(|error| {
                IngestError::Malformed(format!("invalid {archive_kind} entry: {error}"))
            })?;
            let name = file.name().unwrap_or_default().to_ascii_lowercase();
            if !name.ends_with(extension) {
                continue;
            }
            if file.size() > 64 * 1024 * 1024 {
                return Err(IngestError::Malformed(format!(
                    "{archive_kind} entry exceeds the 64 MiB safety limit"
                )));
            }
            let mut contents = Vec::new();
            file.take(64 * 1024 * 1024)
                .read_to_end(&mut contents)
                .map_err(|error| {
                    IngestError::Malformed(format!("invalid {archive_kind} entry: {error}"))
                })?;
            return Ok(contents);
        }
    }
    Err(IngestError::Malformed(format!(
        "{archive_kind} archive does not contain a supported document"
    )))
}

fn extract_kml_text(bytes: &[u8]) -> Result<String, IngestError> {
    Ok(decode_xml_bytes(&extract_archive_bytes(
        bytes,
        &[".kml"],
        "KMZ",
    )?))
}

fn parser_for_manifest(manifest: &PluginManifest) -> Result<BytesParser, String> {
    let format = manifest
        .data_source
        .as_ref()
        .map(|source| source.format.to_ascii_lowercase())
        .unwrap_or_else(|| "json".into());
    let plugin_id = manifest.id.clone();
    let limit = manifest
        .rendering
        .as_ref()
        .and_then(|rendering| rendering.max_entities)
        .unwrap_or(5_000) as usize;

    if format == "csv" || format == "text/csv" {
        if let Some(mapping) = &manifest.field_mapping {
            let mapping = CsvRecordMapping {
                id: mapping.id.clone().into(),
                latitude: mapping.latitude.clone().into(),
                longitude: mapping.longitude.clone().into(),
                label: mapping.label.clone().map(Into::into),
                altitude: mapping.altitude.clone().map(Into::into),
                timestamp: mapping.timestamp.clone().map(Into::into),
                limit,
            };
            return Ok(Arc::new(move |bytes| {
                let bytes = extract_archive_bytes(bytes, &[".csv", ".tsv", ".txt"], "CSV")?;
                parse_csv_records(&bytes, &mapping, &plugin_id)
            }));
        }
        return Ok(Arc::new(move |bytes| {
            let bytes = extract_archive_bytes(bytes, &[".csv", ".tsv", ".txt"], "CSV")?;
            parse_auto_csv(&bytes, &plugin_id, limit)
        }));
    }

    if format == "kml" || format == "kmz" {
        return Ok(Arc::new(move |bytes| {
            let text = extract_kml_text(bytes)?;
            Ok(parse_kml(&text, &plugin_id, limit))
        }));
    }

    if format == "gdelt-events" {
        let metadata = manifest.source_metadata.clone();
        return Ok(Arc::new(move |bytes| {
            parse_gdelt_events(bytes, &plugin_id, metadata.as_ref(), limit)
        }));
    }

    if format == "tradingview-economic-calendar" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "tradingview-economic-calendar sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(error.to_string()))?;
            Ok(parse_tradingview_economic_calendar(
                &payload, &plugin_id, &context, limit,
            ))
        }));
    }
    if format == "spdr-etf-holdings" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "spdr-etf-holdings sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            let entities = parse_spdr_etf_holdings(bytes, &plugin_id, &context, limit);
            if entities.is_empty() {
                // An ETF always has holdings: empty means the workbook was
                // unreadable or its layout changed. Erroring keeps the last
                // valid snapshot instead of erasing it.
                return Err(IngestError::Malformed(
                    "spdr holdings workbook parsed to zero entities".to_owned(),
                ));
            }
            Ok(entities)
        }));
    }
    if format == "forexfactory-calendar" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "forexfactory-calendar sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_forexfactory_calendar(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }
    if format == "cftc-cot-disaggregated"
        || format == "cftc-cot-financial"
        || format == "cftc-cot-socrata"
    {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "CFTC positioning sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        let metadata = manifest.source_metadata.clone();
        let report_type = if format == "cftc-cot-financial" {
            "financial-futures".to_owned()
        } else {
            metadata
                .as_ref()
                .and_then(|metadata| metadata.get("reportType"))
                .and_then(Value::as_str)
                .unwrap_or("disaggregated-futures")
                .to_owned()
        };
        let use_socrata = format == "cftc-cot-socrata";
        return Ok(Arc::new(move |bytes| {
            if use_socrata {
                let payload: Value = serde_json::from_slice(bytes)
                    .map_err(|error| IngestError::Malformed(error.to_string()))?;
                Ok(parse_cftc_socrata(
                    &payload,
                    &plugin_id,
                    &context,
                    metadata.as_ref(),
                    report_type.as_str(),
                    limit,
                ))
            } else {
                Ok(parse_cftc_cot(
                    bytes,
                    &plugin_id,
                    &context,
                    metadata.as_ref(),
                    report_type.as_str(),
                    limit,
                ))
            }
        }));
    }

    if matches!(
        format.as_str(),
        "deribit-options"
            | "deribit-perpetual"
            | "coinbase-orderbook"
            | "kraken-orderbook"
            | "kraken-perpetuals"
            | "ecb-fx"
    ) {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                format!("{format} sources require x-wwv-source anchorLatitude and anchorLongitude")
            })?;
        return Ok(Arc::new(move |bytes| {
            if format == "deribit-options" {
                let payload: Value = serde_json::from_slice(bytes)
                    .map_err(|error| IngestError::Malformed(error.to_string()))?;
                Ok(parse_deribit_options(&payload, &plugin_id, &context, limit))
            } else if format == "deribit-perpetual" {
                let payload: Value = serde_json::from_slice(bytes)
                    .map_err(|error| IngestError::Malformed(error.to_string()))?;
                Ok(parse_deribit_perpetual(&payload, &plugin_id, &context))
            } else if format == "coinbase-orderbook" {
                let payload: Value = serde_json::from_slice(bytes)
                    .map_err(|error| IngestError::Malformed(error.to_string()))?;
                Ok(parse_coinbase_orderbook(&payload, &plugin_id, &context))
            } else if format == "kraken-orderbook" {
                let payload: Value = serde_json::from_slice(bytes)
                    .map_err(|error| IngestError::Malformed(error.to_string()))?;
                Ok(parse_kraken_orderbook(&payload, &plugin_id, &context))
            } else if format == "kraken-perpetuals" {
                let payload: Value = serde_json::from_slice(bytes)
                    .map_err(|error| IngestError::Malformed(error.to_string()))?;
                Ok(parse_kraken_perpetuals(
                    &payload, &plugin_id, &context, limit,
                ))
            } else {
                Ok(parse_ecb_fx(&decode_xml_bytes(bytes), &plugin_id, &context))
            }
        }));
    }

    if matches!(
        format.as_str(),
        "nyfed-reference-rates" | "nyfed-reverse-repo" | "nyfed-soma-holdings"
    ) {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                format!("{format} sources require x-wwv-source anchorLatitude and anchorLongitude")
            })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(error.to_string()))?;
            if format == "nyfed-reference-rates" {
                Ok(parse_nyfed_reference_rates(
                    &payload, &plugin_id, &context, limit,
                ))
            } else if format == "nyfed-reverse-repo" {
                Ok(parse_nyfed_reverse_repo(&payload, &plugin_id, &context))
            } else {
                Ok(parse_nyfed_soma_holdings(&payload, &plugin_id, &context))
            }
        }));
    }

    if format == "fred-series" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "fred-series sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        let source_credit = manifest
            .source_metadata
            .as_ref()
            .and_then(|metadata| metadata.get("sourceCredit"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        return Ok(Arc::new(move |bytes| {
            Ok(parse_fred_series(
                bytes,
                &plugin_id,
                &context,
                source_credit.as_deref(),
            ))
        }));
    }

    if format == "treasury-yield-curve" {
        let context = context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
            "treasury-yield-curve sources require x-wwv-source anchorLatitude and anchorLongitude"
                .to_owned()
        })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_treasury_yield_curve(bytes, &plugin_id, &context))
        }));
    }

    if format == "finra-short-volume" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "finra-short-volume sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_finra_short_volume(bytes, &plugin_id, &context, limit))
        }));
    }

    if format == "caiso-lmp" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "caiso-lmp sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_caiso_lmp(bytes, &plugin_id, &context, limit))
        }));
    }

    if format == "caiso-net-demand" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "caiso-net-demand sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_caiso_net_demand(bytes, &plugin_id, &context))
        }));
    }

    if format == "caiso-fuel-mix" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "caiso-fuel-mix sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_caiso_fuel_mix(bytes, &plugin_id, &context, limit))
        }));
    }

    if format == "caiso-ra-capacity" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "caiso-ra-capacity sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_caiso_ra_capacity(bytes, &plugin_id, &context))
        }));
    }

    if format == "nyiso-lbmp" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "nyiso-lbmp sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_nyiso_lbmp(bytes, &plugin_id, &context, limit))
        }));
    }

    if format == "ieso-zonal-prices" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "ieso-zonal-prices sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_ieso_zonal_prices(bytes, &plugin_id, &context, limit))
        }));
    }

    if format == "miso-binding-constraints" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "miso-binding-constraints sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_miso_binding_constraints(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "miso-scheduled-interchange" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "miso-scheduled-interchange sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_miso_scheduled_interchange(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "miso-realtime-load" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "miso-realtime-load sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_miso_realtime_load(bytes, &plugin_id, &context, limit))
        }));
    }

    if format == "miso-generation-outages" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "miso-generation-outages sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_miso_generation_outages(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "miso-regional-transfer" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "miso-regional-transfer sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_miso_regional_transfer(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "miso-reserve-margin" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "miso-reserve-margin sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_miso_reserve_margin(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "miso-renewable-generation" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "miso-renewable-generation sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_miso_renewables(bytes, &plugin_id, &context, limit))
        }));
    }

    if format == "isone-fiveminute-lmp" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "isone-fiveminute-lmp sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_isone_fiveminute_lmp(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "isone-single-source-contingency" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "isone-single-source-contingency sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_isone_single_source_contingency(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "isone-transfer-capability" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "isone-transfer-capability sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_isone_transfer_capability(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "isone-fiveminute-system-load" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "isone-fiveminute-system-load sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_isone_fiveminute_system_load(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "isone-zonal-load" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "isone-zonal-load sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_isone_zonal_load(bytes, &plugin_id, &context, limit))
        }));
    }

    if format == "isone-dayahead-demand" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "isone-dayahead-demand sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_isone_dayahead_demand(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "isone-dayahead-lmp" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "isone-dayahead-lmp sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_isone_dayahead_lmp(bytes, &plugin_id, &context, limit))
        }));
    }

    if format == "isone-dispatch-fuel-mix" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "isone-dispatch-fuel-mix sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_isone_dispatch_fuel_mix(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "isone-dart-lmp" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "isone-dart-lmp sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_isone_dart_lmp(bytes, &plugin_id, &context, limit))
        }));
    }

    if format == "isone-transmission-outages" {
        let context = context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
            "isone-transmission-outages sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_isone_transmission_outages(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "isone-hourly-system-demand" {
        let context = context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
            "isone-hourly-system-demand sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_isone_hourly_system_demand(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "isone-reliability-load-forecast" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "isone-reliability-load-forecast sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_isone_reliability_load_forecast(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "miso-area-control-error" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "miso-area-control-error sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_miso_area_control_error(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "miso-ancillary-prices" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "miso-ancillary-prices sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_miso_ancillary_prices(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "spp-realtime-prices" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "spp-realtime-prices sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_spp_realtime_prices(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "miso-generation-mix" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "miso-generation-mix sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_miso_generation_mix(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "miso-hub-prices" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "miso-hub-prices sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_miso_hub_prices(bytes, &plugin_id, &context, limit))
        }));
    }

    if format == "aemo-predispatch" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "aemo-predispatch sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_aemo_predispatch(bytes, &plugin_id, &context, limit))
        }));
    }

    if format == "aemo-dispatchis" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "aemo-dispatchis sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_aemo_dispatchis(bytes, &plugin_id, &context, limit))
        }));
    }

    if format == "aemo-tradingis" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "aemo-tradingis sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_aemo_tradingis(bytes, &plugin_id, &context, limit))
        }));
    }

    if format == "ercot-realtime-prices" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "ercot-realtime-prices sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_ercot_realtime_prices(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "ercot-fuel-mix" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "ercot-fuel-mix sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_ercot_fuel_mix(bytes, &plugin_id, &context, limit))
        }));
    }

    if format == "ercot-supply-demand" {
        let context = context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
            "ercot-supply-demand sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_ercot_supply_demand(bytes, &plugin_id, &context))
        }));
    }

    if format == "nyiso-fuel-mix" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "nyiso-fuel-mix sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_nyiso_fuel_mix(bytes, &plugin_id, &context, limit))
        }));
    }

    if format == "nyiso-load-forecast" {
        let context = context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
            "nyiso-load-forecast sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_nyiso_load_forecast(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "ercot-system-demand" {
        let context = context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
            "ercot-system-demand sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_ercot_system_demand(bytes, &plugin_id, &context))
        }));
    }

    if format == "ercot-ancillary-services" {
        let context = context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
            "ercot-ancillary-services sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_ercot_ancillary_services(bytes, &plugin_id, &context))
        }));
    }

    if format == "ercot-dc-tie-flows" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "ercot-dc-tie-flows sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_ercot_dc_tie_flows(bytes, &plugin_id, &context, limit))
        }));
    }

    if format == "ieso-fuel-mix" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "ieso-fuel-mix sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_ieso_fuel_mix(bytes, &plugin_id, &context, limit))
        }));
    }

    if format == "ieso-da-zonal-price" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "ieso-da-zonal-price sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_ieso_da_zonal_price(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "ieso-da-intertie-lmp" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "ieso-da-intertie-lmp sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_ieso_da_intertie_lmp(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "ieso-adequacy" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "ieso-adequacy sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_ieso_adequacy(bytes, &plugin_id, &context, limit))
        }));
    }

    if format == "ieso-variable-generation-forecast" {
        let context = context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
            "ieso-variable-generation-forecast sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_ieso_variable_generation_forecast(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "ieso-rt-intertie-or-lmp" {
        let context = context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
            "ieso-rt-intertie-or-lmp sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_ieso_rt_intertie_or_lmp(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "ieso-rt-intertie-lmp" {
        let context = context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
            "ieso-rt-intertie-lmp sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_ieso_rt_intertie_lmp(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "ieso-intertie-flows" {
        let context = context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
            "ieso-intertie-flows sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_ieso_intertie_flows(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "elexon-market-index" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "elexon-market-index sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_elexon_market_index(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "elexon-system-prices" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "elexon-system-prices sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_elexon_system_prices(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "elexon-generation-mix" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "elexon-generation-mix sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_elexon_generation_mix(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "cboe-daily-options-statistics" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "cboe-daily-options-statistics sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_cboe_daily_options_statistics(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "eia-natural-gas-storage" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "eia-natural-gas-storage sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_eia_natgas_storage(bytes, &plugin_id, &context, limit))
        }));
    }

    if format == "eia-wpsr-table" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "eia-wpsr-table sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        let metadata = manifest.source_metadata.clone();
        return Ok(Arc::new(move |bytes| {
            Ok(parse_eia_wpsr_table(
                bytes,
                &plugin_id,
                &context,
                metadata.as_ref(),
                limit,
            ))
        }));
    }

    if format == "treasury-tga-liquidity" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "treasury-tga-liquidity sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes).map_err(|error| {
                IngestError::Malformed(format!("invalid Treasury operating cash JSON: {error}"))
            })?;
            Ok(parse_treasury_tga_liquidity(&payload, &plugin_id, &context))
        }));
    }

    if format == "treasury-auctions" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "treasury-auctions sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes).map_err(|error| {
                IngestError::Malformed(format!("invalid Treasury auctions JSON: {error}"))
            })?;
            Ok(parse_treasury_auctions(
                &payload, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "deribit-futures-term-structure" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "deribit-futures-term-structure sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes).map_err(|error| {
                IngestError::Malformed(format!("invalid JSON payload: {error}"))
            })?;
            Ok(parse_deribit_futures_term_structure(
                &payload, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "deribit-volatility-index" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "deribit-volatility-index sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes).map_err(|error| {
                IngestError::Malformed(format!("invalid JSON payload: {error}"))
            })?;
            Ok(parse_deribit_volatility_index(
                &payload, &plugin_id, &context,
            ))
        }));
    }
    if format == "deribit-orderbook-depth" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "deribit-orderbook-depth sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes).map_err(|error| {
                IngestError::Malformed(format!("invalid JSON payload: {error}"))
            })?;
            Ok(parse_deribit_orderbook_depth(
                &payload, &plugin_id, &context,
            ))
        }));
    }

    if format == "okx-swap-liquidity" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "okx-swap-liquidity sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes).map_err(|error| {
                IngestError::Malformed(format!("invalid JSON payload: {error}"))
            })?;
            Ok(parse_okx_swap_liquidity(
                &payload, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "okx-options-greeks" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "okx-options-greeks sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes).map_err(|error| {
                IngestError::Malformed(format!("invalid JSON payload: {error}"))
            })?;
            Ok(parse_okx_options_greeks(
                &payload, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "edge-crypto-liquidations" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "edge-crypto-liquidations sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes).map_err(|error| {
                IngestError::Malformed(format!("invalid Edge liquidation JSON: {error}"))
            })?;
            Ok(parse_edge_crypto_liquidations(
                &payload, &plugin_id, &context, limit,
            ))
        }));
    }
    if format == "edge-funding-arbitrage" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "edge-funding-arbitrage sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes).map_err(|error| {
                IngestError::Malformed(format!("invalid Edge funding JSON: {error}"))
            })?;
            Ok(parse_edge_funding_arbitrage(
                &payload, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "mexc-futures-positioning" {
        let context = context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
            "mexc-futures-positioning sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes).map_err(|error| {
                IngestError::Malformed(format!("invalid MEXC futures JSON: {error}"))
            })?;
            Ok(parse_mexc_futures_positioning(
                &payload, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "htx-futures-positioning" {
        let context = context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
            "htx-futures-positioning sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes).map_err(|error| {
                IngestError::Malformed(format!("invalid HTX futures JSON: {error}"))
            })?;
            Ok(parse_htx_futures_positioning(
                &payload, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "crypto-sentiment-positioning" {
        let context = context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
            "crypto-sentiment-positioning sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes).map_err(|error| {
                IngestError::Malformed(format!("invalid crypto sentiment JSON: {error}"))
            })?;
            Ok(parse_crypto_sentiment_positioning(
                &payload, &plugin_id, &context,
            ))
        }));
    }

    if format == "coingecko-derivatives-positioning" {
        let context = context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
            "coingecko-derivatives-positioning sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes).map_err(|error| {
                IngestError::Malformed(format!("invalid CoinGecko derivatives JSON: {error}"))
            })?;
            Ok(parse_coingecko_derivatives_positioning(
                &payload, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "bitget-futures-positioning" {
        let context = context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
            "bitget-futures-positioning sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes).map_err(|error| {
                IngestError::Malformed(format!("invalid Bitget futures JSON: {error}"))
            })?;
            Ok(parse_bitget_futures_positioning(
                &payload, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "kucoin-futures-positioning" {
        let context = context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
            "kucoin-futures-positioning sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes).map_err(|error| {
                IngestError::Malformed(format!("invalid KuCoin futures JSON: {error}"))
            })?;
            Ok(parse_kucoin_futures_positioning(
                &payload, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "gateio-futures-positioning" {
        let context = context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
            "gateio-futures-positioning sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes).map_err(|error| {
                IngestError::Malformed(format!("invalid Gate.io futures JSON: {error}"))
            })?;
            Ok(parse_gateio_futures_positioning(
                &payload, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "bitfinex-spot-liquidity" {
        let context = context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
            "bitfinex-spot-liquidity sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes).map_err(|error| {
                IngestError::Malformed(format!("invalid Bitfinex ticker JSON: {error}"))
            })?;
            Ok(parse_bitfinex_spot_liquidity(
                &payload, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "bitstamp-spot-liquidity" {
        let context = context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
            "bitstamp-spot-liquidity sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes).map_err(|error| {
                IngestError::Malformed(format!("invalid Bitstamp ticker JSON: {error}"))
            })?;
            Ok(parse_bitstamp_spot_liquidity(
                &payload, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "coinbase-spot-liquidity" {
        let context = context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
            "coinbase-spot-liquidity sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes).map_err(|error| {
                IngestError::Malformed(format!("invalid Coinbase stats JSON: {error}"))
            })?;
            Ok(parse_coinbase_spot_liquidity(
                &payload, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "sec-ftd" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "sec-ftd sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_sec_fails_to_deliver(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "cboe-volatility-term-structure" {
        let context = context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
            "cboe-volatility-term-structure sources require x-wwv-source anchorLatitude and anchorLongitude"
                .to_owned()
        })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(error.to_string()))?;
            Ok(parse_cboe_volatility(&payload, &plugin_id, &context))
        }));
    }

    if format == "nasdaq-calendar" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "nasdaq-calendar sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(error.to_string()))?;
            Ok(parse_nasdaq_calendar(&payload, &plugin_id, &context, limit))
        }));
    }

    if format == "dol-weekly-claims" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "dol-weekly-claims sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_dol_weekly_claims(bytes, &plugin_id, &context, limit))
        }));
    }

    if format == "eia-weekly-petroleum" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "eia-weekly-petroleum sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_eia_weekly_petroleum(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "eia-weekly-gas-storage" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "eia-weekly-gas-storage sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_eia_weekly_gas_storage(
                bytes, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "bls-series" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "bls-series sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(error.to_string()))?;
            Ok(parse_bls_series(&payload, &plugin_id, &context))
        }));
    }

    if format == "nasdaq-trader-rss" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "nasdaq-trader-rss sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            Ok(parse_nasdaq_trader_rss(
                &decode_xml_bytes(bytes),
                &plugin_id,
                &context,
                limit,
            ))
        }));
    }

    if format == "worldbank-news" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "worldbank-news sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(error.to_string()))?;
            Ok(parse_worldbank_news(&payload, &plugin_id, &context, limit))
        }));
    }

    if format == "worldbank-indicator" {
        let metadata = manifest.source_metadata.as_ref().ok_or_else(|| {
            "worldbank-indicator sources require x-wwv-source anchorLatitude and anchorLongitude"
                .to_owned()
        })?;
        let context = context_from_metadata(Some(metadata)).ok_or_else(|| {
            "worldbank-indicator sources require x-wwv-source anchorLatitude and anchorLongitude"
                .to_owned()
        })?;
        let spec = WorldBankIndicatorSpec {
            code: metadata
                .get("indicatorCode")
                .and_then(Value::as_str)
                .ok_or_else(|| "worldbank-indicator sources require indicatorCode".to_owned())?
                .to_owned(),
            name: metadata
                .get("indicatorName")
                .and_then(Value::as_str)
                .ok_or_else(|| "worldbank-indicator sources require indicatorName".to_owned())?
                .to_owned(),
            unit: metadata
                .get("indicatorUnit")
                .and_then(Value::as_str)
                .unwrap_or("value")
                .to_owned(),
        };
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(error.to_string()))?;
            Ok(parse_worldbank_indicators(
                &payload, &plugin_id, &context, &spec, limit,
            ))
        }));
    }

    if format == "sec-company-facts" {
        let metadata = manifest.source_metadata.as_ref().ok_or_else(|| {
            "sec-company-facts sources require x-wwv-source anchorLatitude and anchorLongitude"
                .to_owned()
        })?;
        let context = context_from_metadata(Some(metadata)).ok_or_else(|| {
            "sec-company-facts sources require x-wwv-source anchorLatitude and anchorLongitude"
                .to_owned()
        })?;
        let ticker = metadata
            .get("ticker")
            .and_then(Value::as_str)
            .ok_or_else(|| "sec-company-facts sources require ticker".to_owned())?
            .to_owned();
        let company_name = metadata
            .get("companyName")
            .and_then(Value::as_str)
            .ok_or_else(|| "sec-company-facts sources require companyName".to_owned())?
            .to_owned();
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(error.to_string()))?;
            Ok(parse_sec_company_facts(
                &payload,
                &plugin_id,
                &context,
                &ticker,
                &company_name,
                limit,
            ))
        }));
    }

    if format == "ecb-sdw-series" {
        let metadata = manifest.source_metadata.as_ref().ok_or_else(|| {
            "ecb-sdw-series sources require x-wwv-source anchorLatitude and anchorLongitude"
                .to_owned()
        })?;
        let context = context_from_metadata(Some(metadata)).ok_or_else(|| {
            "ecb-sdw-series sources require x-wwv-source anchorLatitude and anchorLongitude"
                .to_owned()
        })?;
        let series_label = metadata
            .get("seriesLabel")
            .and_then(Value::as_str)
            .ok_or_else(|| "ecb-sdw-series sources require seriesLabel".to_owned())?
            .to_owned();
        let unit = metadata
            .get("seriesUnit")
            .and_then(Value::as_str)
            .unwrap_or("percent")
            .to_owned();
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(error.to_string()))?;
            Ok(parse_ecb_sdw_series(
                &payload,
                &plugin_id,
                &context,
                &series_label,
                &unit,
                limit,
            ))
        }));
    }

    if format == "treasury-fiscal" {
        let metadata = manifest.source_metadata.as_ref().ok_or_else(|| {
            "treasury-fiscal sources require x-wwv-source anchorLatitude and anchorLongitude"
                .to_owned()
        })?;
        let context = context_from_metadata(Some(metadata)).ok_or_else(|| {
            "treasury-fiscal sources require x-wwv-source anchorLatitude and anchorLongitude"
                .to_owned()
        })?;
        let dataset_kind = metadata
            .get("datasetKind")
            .and_then(Value::as_str)
            .ok_or_else(|| "treasury-fiscal sources require datasetKind".to_owned())?
            .to_owned();
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(error.to_string()))?;
            Ok(parse_treasury_fiscal(
                &payload,
                &plugin_id,
                &context,
                &dataset_kind,
                limit,
            ))
        }));
    }

    if format == "openfda-enforcement" {
        let metadata = manifest
            .source_metadata
            .as_ref()
            .ok_or_else(|| "openfda-enforcement requires context metadata".to_owned())?;
        let context = context_from_metadata(Some(metadata))
            .ok_or_else(|| "openfda-enforcement requires context metadata".to_owned())?;
        let product_kind = metadata
            .get("productKind")
            .and_then(Value::as_str)
            .unwrap_or("drug")
            .to_owned();
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(error.to_string()))?;
            Ok(parse_openfda_enforcement(
                &payload,
                &plugin_id,
                &context,
                &product_kind,
                limit,
            ))
        }));
    }

    if format == "openfda-regulatory" {
        let metadata = manifest
            .source_metadata
            .as_ref()
            .ok_or_else(|| "openfda-regulatory requires context metadata".to_owned())?;
        let context = context_from_metadata(Some(metadata))
            .ok_or_else(|| "openfda-regulatory requires context metadata".to_owned())?;
        let dataset_kind = metadata
            .get("datasetKind")
            .and_then(Value::as_str)
            .unwrap_or("drug-application")
            .to_owned();
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(error.to_string()))?;
            Ok(parse_openfda_regulatory(
                &payload,
                &plugin_id,
                &context,
                &dataset_kind,
                limit,
            ))
        }));
    }

    if format == "clinicaltrials-study" {
        let metadata = manifest
            .source_metadata
            .as_ref()
            .ok_or_else(|| "clinicaltrials-study requires context metadata".to_owned())?;
        let context = context_from_metadata(Some(metadata))
            .ok_or_else(|| "clinicaltrials-study requires context metadata".to_owned())?;
        let therapeutic_area = metadata
            .get("therapeuticArea")
            .and_then(Value::as_str)
            .unwrap_or("clinical research")
            .to_owned();
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(error.to_string()))?;
            Ok(parse_clinicaltrials(
                &payload,
                &plugin_id,
                &context,
                &therapeutic_area,
                limit,
            ))
        }));
    }

    if format == "federal-register" {
        let metadata = manifest.source_metadata.as_ref().ok_or_else(|| {
            "federal-register sources require x-wwv-source anchorLatitude and anchorLongitude"
                .to_owned()
        })?;
        let context = context_from_metadata(Some(metadata)).ok_or_else(|| {
            "federal-register sources require x-wwv-source anchorLatitude and anchorLongitude"
                .to_owned()
        })?;
        let agency_focus = metadata
            .get("agencyFocus")
            .and_then(Value::as_str)
            .unwrap_or("regulatory")
            .to_owned();
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(error.to_string()))?;
            Ok(parse_federal_register(
                &payload,
                &plugin_id,
                &context,
                &agency_focus,
                limit,
            ))
        }));
    }

    if format == "ndbc-realtime" {
        let metadata = manifest.source_metadata.as_ref().ok_or_else(|| {
            "ndbc-realtime sources require x-wwv-source anchorLatitude and anchorLongitude"
                .to_owned()
        })?;
        let context = context_from_metadata(Some(metadata)).ok_or_else(|| {
            "ndbc-realtime sources require x-wwv-source anchorLatitude and anchorLongitude"
                .to_owned()
        })?;
        let station_id = metadata
            .get("stationId")
            .and_then(Value::as_str)
            .unwrap_or("unknown")
            .to_owned();
        return Ok(Arc::new(move |bytes| {
            let text = decode_xml_bytes(bytes);
            Ok(parse_ndbc_realtime(
                &text,
                &plugin_id,
                &context,
                &station_id,
            ))
        }));
    }

    if format == "noaa-coops" {
        let metadata = manifest.source_metadata.as_ref().ok_or_else(|| {
            "noaa-coops sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        let context = context_from_metadata(Some(metadata)).ok_or_else(|| {
            "noaa-coops sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        let dataset_kind = metadata
            .get("datasetKind")
            .and_then(Value::as_str)
            .unwrap_or("water-level")
            .to_owned();
        let flood_review_threshold = metadata.get("floodReviewThreshold").and_then(Value::as_f64);
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(error.to_string()))?;
            Ok(parse_noaa_coops(
                &payload,
                &plugin_id,
                &context,
                &dataset_kind,
                limit,
                flood_review_threshold,
            ))
        }));
    }

    if format == "metno-weather" {
        let metadata = manifest.source_metadata.as_ref().ok_or_else(|| {
            "metno-weather sources require x-wwv-source anchorLatitude and anchorLongitude"
                .to_owned()
        })?;
        let context = context_from_metadata(Some(metadata)).ok_or_else(|| {
            "metno-weather sources require x-wwv-source anchorLatitude and anchorLongitude"
                .to_owned()
        })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(error.to_string()))?;
            Ok(parse_metno_weather(&payload, &plugin_id, &context, limit))
        }));
    }

    if format == "nws-weather" {
        let metadata = manifest.source_metadata.as_ref().ok_or_else(|| {
            "nws-weather sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        let context = context_from_metadata(Some(metadata)).ok_or_else(|| {
            "nws-weather sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(error.to_string()))?;
            Ok(parse_nws_weather(&payload, &plugin_id, &context, limit))
        }));
    }

    if format == "space-weather" {
        let metadata = manifest.source_metadata.as_ref().ok_or_else(|| {
            "space-weather sources require x-wwv-source anchorLatitude and anchorLongitude"
                .to_owned()
        })?;
        let context = context_from_metadata(Some(metadata)).ok_or_else(|| {
            "space-weather sources require x-wwv-source anchorLatitude and anchorLongitude"
                .to_owned()
        })?;
        let dataset_kind = metadata
            .get("datasetKind")
            .and_then(Value::as_str)
            .ok_or_else(|| "space-weather sources require datasetKind".to_owned())?
            .to_owned();
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(error.to_string()))?;
            Ok(parse_space_weather(
                &payload,
                &plugin_id,
                &context,
                &dataset_kind,
                limit,
            ))
        }));
    }

    if format == "faa-airport-events" {
        let metadata = manifest.source_metadata.as_ref().ok_or_else(|| {
            "faa-airport-events sources require x-wwv-source anchorLatitude and anchorLongitude"
                .to_owned()
        })?;
        let context = context_from_metadata(Some(metadata)).ok_or_else(|| {
            "faa-airport-events sources require x-wwv-source anchorLatitude and anchorLongitude"
                .to_owned()
        })?;
        let event_kind = metadata
            .get("eventKind")
            .and_then(Value::as_str)
            .ok_or_else(|| "faa-airport-events sources require eventKind".to_owned())?
            .to_owned();
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(error.to_string()))?;
            Ok(parse_faa_airport_events(
                &payload,
                &plugin_id,
                &context,
                &event_kind,
                limit,
            ))
        }));
    }

    if format == "dwell-port-logistics" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "dwell-port-logistics sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(error.to_string()))?;
            Ok(parse_dwell_series(&payload, &plugin_id, &context, limit))
        }));
    }

    if format == "maritime-chokepoint" {
        let metadata = manifest.source_metadata.as_ref().ok_or_else(|| {
            "maritime-chokepoint sources require x-wwv-source anchorLatitude and anchorLongitude"
                .to_owned()
        })?;
        let context = context_from_metadata(Some(metadata)).ok_or_else(|| {
            "maritime-chokepoint sources require x-wwv-source anchorLatitude and anchorLongitude"
                .to_owned()
        })?;
        let dataset_kind = metadata
            .get("datasetKind")
            .and_then(Value::as_str)
            .ok_or_else(|| "maritime-chokepoint sources require datasetKind".to_owned())?
            .to_owned();
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(error.to_string()))?;
            Ok(parse_maritime_chokepoint(
                &payload,
                &plugin_id,
                &context,
                &dataset_kind,
                limit,
            ))
        }));
    }

    if format == "hormuz-crossings" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "hormuz-crossings sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(error.to_string()))?;
            Ok(parse_hormuz_crossings(
                &payload, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "kalshi-markets" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "kalshi-markets sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(error.to_string()))?;
            Ok(parse_kalshi_markets(&payload, &plugin_id, &context, limit))
        }));
    }

    if format == "polymarket-markets" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "polymarket-markets sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(error.to_string()))?;
            Ok(parse_polymarket_markets(
                &payload, &plugin_id, &context, limit,
            ))
        }));
    }

    if format == "news-rss" {
        let base_url = manifest
            .data_source
            .as_ref()
            .map(|source| source.url.clone());
        let metadata = manifest.source_metadata.as_ref().ok_or_else(|| {
            "news-rss sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        let context = context_from_metadata(Some(metadata)).ok_or_else(|| {
            "news-rss sources require x-wwv-source anchorLatitude and anchorLongitude".to_owned()
        })?;
        let exclude_keywords = metadata
            .get("excludeKeywords")
            .and_then(Value::as_array)
            .map(|values| {
                values
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        return Ok(Arc::new(move |bytes| {
            Ok(parse_news_rss(
                &decode_xml_bytes(bytes),
                &plugin_id,
                &context,
                limit,
                base_url.as_deref(),
                &exclude_keywords,
            ))
        }));
    }

    if format == "sec-current-filings-atom" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "sec-current-filings-atom sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        let accepted_forms = manifest
            .source_metadata
            .as_ref()
            .and_then(|metadata| metadata.get("secFormTypes"))
            .and_then(Value::as_array)
            .map(|forms| {
                forms
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            });
        return Ok(Arc::new(move |bytes| {
            Ok(parse_sec_current_filings_atom(
                &decode_xml_bytes(bytes),
                &plugin_id,
                &context,
                limit,
                accepted_forms.as_deref(),
            ))
        }));
    }

    if format == "sec-company-filings" {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                "sec-company-filings sources require x-wwv-source anchorLatitude and anchorLongitude"
                    .to_owned()
            })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes).map_err(|error| {
                IngestError::Malformed(format!("invalid SEC EDGAR JSON: {error}"))
            })?;
            Ok(parse_sec_company_filings(
                &payload, &plugin_id, &context, limit,
            ))
        }));
    }

    if matches!(
        format.as_str(),
        "yahoo-news"
            | "yahoo-chart-levels"
            | "yahoo-intraday-momentum"
            | "yahoo-premarket-momentum"
            | "yahoo-options"
    ) {
        let context =
            context_from_metadata(manifest.source_metadata.as_ref()).ok_or_else(|| {
                format!("{format} sources require x-wwv-source anchorLatitude and anchorLongitude")
            })?;
        return Ok(Arc::new(move |bytes| {
            let payload: Value = serde_json::from_slice(bytes)
                .map_err(|error| IngestError::Malformed(format!("invalid Yahoo JSON: {error}")))?;
            Ok(match format.as_str() {
                "yahoo-news" => parse_yahoo_news(&payload, &plugin_id, &context, limit),
                "yahoo-chart-levels" => parse_yahoo_chart_levels(&payload, &plugin_id, &context),
                "yahoo-intraday-momentum" => {
                    parse_yahoo_intraday_momentum(&payload, &plugin_id, &context)
                }
                "yahoo-premarket-momentum" => {
                    parse_yahoo_premarket_momentum(&payload, &plugin_id, &context)
                }
                "yahoo-options" => parse_yahoo_options_chain(&payload, &plugin_id, &context),
                _ => vec![],
            })
        }));
    }

    if matches!(
        format.as_str(),
        "gdacs-rss" | "georss" | "gml" | "ndbc-xml" | "unesco-xml"
    ) {
        return Ok(Arc::new(move |bytes| {
            let text = decode_xml_bytes(bytes);
            Ok(match format.as_str() {
                "gdacs-rss" => parse_gdacs_rss(&text, &plugin_id, limit),
                "georss" => parse_georss(&text, &plugin_id, limit),
                "gml" => parse_gml_features(&text, &plugin_id, limit),
                "ndbc-xml" => parse_ndbc_stations(&text, &plugin_id, limit),
                "unesco-xml" => parse_unesco_world_heritage(&text, &plugin_id, limit),
                _ => vec![],
            })
        }));
    }

    let array_path = manifest
        .data_source
        .as_ref()
        .and_then(|source| source.array_path.clone());
    let mapping = manifest
        .field_mapping
        .as_ref()
        .map(|mapping| field_mapping(mapping, array_path));
    Ok(Arc::new(move |bytes| {
        let effective_format = if mapping.is_some() && format == "json" {
            "json-mapped"
        } else {
            format.as_str()
        };
        let mut mapping = mapping.clone();
        if let Some(mapping) = mapping.as_mut() {
            mapping.limit = limit;
        }
        let bytes = extract_archive_bytes(bytes, &[".geojson", ".json"], "JSON")?;
        parse_json_bytes(
            &bytes,
            &plugin_id,
            effective_format,
            mapping.as_ref(),
            limit,
        )
    }))
}

fn source_from_manifest(path: &Path, manifest: PluginManifest) -> Result<ExternalSource, String> {
    manifest.validate().map_err(|err| err.to_string())?;
    let data_source = manifest
        .data_source
        .clone()
        .ok_or_else(|| "manifest has no dataSource".to_owned())?;
    let mut secret_values: Vec<String> = Vec::new();
    if let Some(requirements) = &manifest.requires {
        for env_var in &requirements.env_vars {
            match std::env::var(env_var) {
                Ok(value) if !value.is_empty() => secret_values.push(value),
                _ => {
                    return Err(format!(
                        "required environment variable {env_var} is not set"
                    ));
                }
            }
        }
    }
    let mut url = interpolate_env(&data_source.url, &mut secret_values)?;
    if let Some(auth) = &data_source.auth {
        if auth.auth_type == "query" {
            let value = std::env::var(&auth.env_var)
                .map_err(|_| format!("missing auth environment variable {}", auth.env_var))?;
            if !value.is_empty() {
                secret_values.push(value.clone());
                let separator = if url.contains('?') { '&' } else { '?' };
                url = format!(
                    "{url}{separator}{}={}",
                    auth.key,
                    urlencoding::encode(&value)
                );
            }
        }
    }
    let parser = parser_for_manifest(&manifest)?;
    let mut headers_resolved: Vec<(String, String)> = Vec::new();
    if let Some(headers) = &data_source.headers {
        for (name, value) in headers {
            headers_resolved.push((name.clone(), interpolate_env(value, &mut secret_values)?));
        }
    }
    if let Some(auth) = &data_source.auth {
        if auth.auth_type == "header" {
            let value = std::env::var(&auth.env_var)
                .map_err(|_| format!("missing auth environment variable {}", auth.env_var))?;
            secret_values.push(value.clone());
            headers_resolved.push((auth.key.clone(), value));
        }
    }
    let mut source =
        HttpSource::new(url, manifest.clone(), parser).with_secret_values(secret_values);
    for (name, value) in headers_resolved {
        source = source.with_header(name, value);
    }
    Ok(ExternalSource {
        source: Arc::new(source),
        interval: Duration::from_millis(data_source.poll_interval_ms.max(1_000)),
        package_path: path.to_path_buf(),
    })
}

fn visit_manifest_files(root: &Path, depth: usize, output: &mut Vec<PathBuf>) {
    if depth > 4 || !root.is_dir() {
        return;
    }
    for filename in ["plugin.json", "wwv-plugin.json"] {
        let candidate = root.join(filename);
        if candidate.is_file() {
            output.push(candidate);
        }
    }
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if path.is_dir() && !matches!(name.as_ref(), ".git" | "target" | "node_modules") {
            visit_manifest_files(&path, depth + 1, output);
        }
    }
}

pub fn load_source_package(path: &Path) -> Result<ExternalSource, String> {
    let text = fs::read_to_string(path).map_err(|err| format!("read failed: {err}"))?;
    let raw: Value = serde_json::from_str(&text).map_err(|err| format!("invalid JSON: {err}"))?;
    let manifest: PluginManifest =
        serde_json::from_value(raw).map_err(|err| format!("invalid plugin manifest: {err}"))?;
    source_from_manifest(path, manifest)
}

pub fn load_external_sources(root: &Path) -> Vec<ExternalSource> {
    let mut files = Vec::new();
    visit_manifest_files(root, 0, &mut files);
    files.sort();
    let mut loaded = Vec::new();
    for file in files {
        let result = (|| {
            let text = fs::read_to_string(&file).map_err(|err| format!("read failed: {err}"))?;
            let raw: Value =
                serde_json::from_str(&text).map_err(|err| format!("invalid JSON: {err}"))?;
            let manifest: PluginManifest = serde_json::from_value(raw)
                .map_err(|err| format!("invalid plugin manifest: {err}"))?;
            source_from_manifest(&file, manifest)
        })();
        match result {
            Ok(source) => {
                debug!(path = %file.display(), "loaded external data source");
                loaded.push(source);
            }
            Err(err) => warn!(path = %file.display(), error = %err, "skipped external data source"),
        }
    }
    loaded
}

/// Whether a source package path falls under an active profile directory.
/// Path components are compared per platform so Windows separators match the
/// same `core`/`generated-*` directories as forward-slash paths.
fn package_matches_profile(package_path: &Path, profiles: &[&str]) -> bool {
    profiles.iter().any(|profile| {
        *profile == "all"
            || package_path
                .components()
                .filter_map(|component| component.as_os_str().to_str())
                .any(|component| {
                    component == *profile
                        || component
                            .strip_prefix(profile)
                            .is_some_and(|suffix| suffix.starts_with('-'))
                        || component
                            .strip_prefix("generated-")
                            .is_some_and(|suffix| suffix == *profile)
                })
    })
}

/// Split a `WWV_DATA_SOURCE_DIRS` value into roots using the platform path-list
/// separator (`:` on Unix, `;` on Windows), which also keeps Windows
/// drive-letter paths such as `C:\data` intact.
fn source_root_paths(raw: &OsStr) -> Vec<PathBuf> {
    std::env::split_paths(raw).collect()
}

pub fn external_source_roots() -> Vec<PathBuf> {
    let configured = std::env::var_os("WWV_DATA_SOURCE_DIRS");
    source_root_paths(
        configured
            .as_deref()
            .unwrap_or_else(|| OsStr::new("data-sources")),
    )
}

#[derive(Clone, Default)]
pub struct ExternalRegistrationReport {
    pub registrations: Vec<crate::SourceRegistration>,
    pub total_discovered: usize,
    pub active_ids: Vec<String>,
    pub inactive_ids: Vec<String>,
    pub disabled_ids: Vec<String>,
}

/// Register external source packages with environment-driven activation controls.
///
/// `WWV_DATA_SOURCE_PROFILE` is `core` by default: first-party curated packages
/// under `data-sources/core`. Use `generated`, `all`, `on-demand`, or comma-separated profiles.
/// `on-demand` registers every package for discovery but activates none unless explicitly enabled.
/// `WWV_ENABLED_SOURCES` and `WWV_DISABLED_SOURCES` accept comma-separated plugin ids
/// and override profile inclusion/exclusion.
pub fn register_external_sources(
    scheduler: &mut crate::IngestScheduler,
) -> ExternalRegistrationReport {
    let profile_raw = std::env::var("WWV_DATA_SOURCE_PROFILE").unwrap_or_else(|_| "core".into());
    let profiles: Vec<&str> = profile_raw.split(',').map(str::trim).collect();
    let explicit_enabled = std::env::var("WWV_ENABLED_SOURCES").ok().map(|raw| {
        raw.split(',')
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .map(str::to_owned)
            .collect::<Vec<_>>()
    });
    let disabled = std::env::var("WWV_DISABLED_SOURCES")
        .ok()
        .map(|raw| {
            raw.split(',')
                .map(str::trim)
                .filter(|id| !id.is_empty())
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let mut report = ExternalRegistrationReport::default();
    for root in external_source_roots() {
        for external in load_external_sources(&root) {
            let id = external.source.manifest().id.clone();
            report.total_discovered += 1;
            if disabled.iter().any(|disabled_id| disabled_id == &id) {
                report.disabled_ids.push(id);
                continue;
            }
            let profile_match = package_matches_profile(&external.package_path, &profiles);
            let explicit_match = explicit_enabled
                .as_ref()
                .is_some_and(|enabled| enabled.iter().any(|enabled_id| enabled_id == &id));
            let active = profile_match || explicit_match;
            let registration = crate::SourceRegistration {
                source: external.source,
                interval: external.interval,
                enabled: active,
            };
            report.registrations.push(registration.clone());
            scheduler.register(registration);
            if active {
                report.active_ids.push(id);
            } else {
                report.inactive_ids.push(id);
            }
        }
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn kmz_archives_extract_the_first_kml_document() {
        let kml = br#"<kml><Document><Placemark><name>Compressed</name><Point><coordinates>2.5,41.5</coordinates></Point></Placemark></Document></kml>"#;
        let mut bytes = Vec::new();
        {
            let mut writer = zip::ZipWriter::new(Cursor::new(&mut bytes));
            writer
                .start_file("doc.kml", zip::write::SimpleFileOptions::default())
                .unwrap();
            writer.write_all(kml).unwrap();
            writer.finish().unwrap();
        }
        let text = extract_kml_text(&bytes).unwrap();
        let entities = parse_kml(&text, "test.kmz", 10);
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].label.as_deref(), Some("Compressed"));
        assert_eq!(entities[0].latitude, 41.5);
        assert_eq!(entities[0].longitude, 2.5);
    }

    #[test]
    fn zipped_csv_and_geojson_entries_are_extracted() {
        let csv = b"name,latitude,longitude\nCompressed,10.5,-20.25\n";
        let mut bytes = Vec::new();
        {
            let mut writer = zip::ZipWriter::new(Cursor::new(&mut bytes));
            writer
                .start_file("rows.csv", zip::write::SimpleFileOptions::default())
                .unwrap();
            writer.write_all(csv).unwrap();
            writer.finish().unwrap();
        }
        let extracted = extract_archive_bytes(&bytes, &[".csv", ".tsv", ".txt"], "CSV").unwrap();
        let entities = parse_auto_csv(&extracted, "test.zip", 10).unwrap();
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].latitude, 10.5);
        assert_eq!(entities[0].longitude, -20.25);
    }

    #[test]
    fn core_packages_parse_and_load_without_required_keys() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data-sources/core");
        let loaded = load_external_sources(&root);
        assert!(
            loaded.len() >= 24,
            "expected at least 24 no-key core packages, got {}",
            loaded.len()
        );
        assert!(loaded
            .iter()
            .any(|source| source.source.manifest().id == "earth.nasa-eonet-events"));
    }

    #[test]
    fn generated_arcgis_packages_have_unique_valid_manifests() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data-sources/generated");
        if !root.exists() {
            return;
        }
        let loaded = load_external_sources(&root);
        let mut ids = std::collections::HashSet::new();
        for source in &loaded {
            assert!(ids.insert(source.source.manifest().id.clone()));
            assert_eq!(
                source
                    .source
                    .manifest()
                    .data_source
                    .as_ref()
                    .unwrap()
                    .format,
                "arcgis-json"
            );
        }
        assert!(
            loaded.len() >= 16_000,
            "expected generated ArcGIS catalog to remain at 16000+ packages, got {}",
            loaded.len()
        );
    }
    #[test]
    fn generated_socrata_packages_have_unique_valid_manifests() {
        let root =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data-sources/generated-socrata");
        if !root.exists() {
            return;
        }
        let loaded = load_external_sources(&root);
        let mut ids = std::collections::HashSet::new();
        for source in &loaded {
            assert!(ids.insert(source.source.manifest().id.clone()));
            assert_eq!(
                source
                    .source
                    .manifest()
                    .data_source
                    .as_ref()
                    .unwrap()
                    .format,
                "json"
            );
        }
        assert!(
            loaded.len() >= 1_300,
            "expected generated Socrata catalog to remain at 1300+ packages, got {}",
            loaded.len()
        );
    }
    #[test]
    fn generated_usgs_water_packages_have_unique_valid_manifests() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../data-sources/generated-usgs-water");
        if !root.exists() {
            return;
        }
        let loaded = load_external_sources(&root);
        let mut ids = std::collections::HashSet::new();
        for source in &loaded {
            assert!(ids.insert(source.source.manifest().id.clone()));
            assert_eq!(
                source
                    .source
                    .manifest()
                    .data_source
                    .as_ref()
                    .unwrap()
                    .format,
                "json-mapped"
            );
        }
        assert_eq!(loaded.len(), 168);
    }

    #[test]
    fn generated_opendatasoft_packages_have_unique_valid_manifests() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../data-sources/generated-opendatasoft");
        if !root.exists() {
            return;
        }
        let loaded = load_external_sources(&root);
        let mut ids = std::collections::HashSet::new();
        for source in &loaded {
            assert!(ids.insert(source.source.manifest().id.clone()));
            assert_eq!(
                source
                    .source
                    .manifest()
                    .data_source
                    .as_ref()
                    .unwrap()
                    .format,
                "json-mapped"
            );
        }
        assert!(
            loaded.len() >= 2_000,
            "expected generated OpenDataSoft catalog to remain at 2000+ packages, got {}",
            loaded.len()
        );
    }

    #[test]
    fn generated_ckan_arcgis_packages_have_unique_valid_manifests() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../data-sources/generated-ckan-arcgis");
        if !root.exists() {
            return;
        }
        let loaded = load_external_sources(&root);
        let mut ids = std::collections::HashSet::new();
        for source in &loaded {
            assert!(ids.insert(source.source.manifest().id.clone()));
            assert_eq!(
                source
                    .source
                    .manifest()
                    .data_source
                    .as_ref()
                    .unwrap()
                    .format,
                "arcgis-json"
            );
        }
        assert!(
            loaded.len() >= 250,
            "expected generated CKAN ArcGIS catalog to remain at 250+ packages, got {}",
            loaded.len()
        );
    }

    #[test]
    fn generated_ckan_open_packages_have_unique_valid_manifests() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../data-sources/generated-ckan-open");
        if !root.exists() {
            return;
        }
        let loaded = load_external_sources(&root);
        let mut ids = std::collections::HashSet::new();
        for source in &loaded {
            assert!(ids.insert(source.source.manifest().id.clone()));
            let format = &source
                .source
                .manifest()
                .data_source
                .as_ref()
                .unwrap()
                .format;
            assert!(matches!(
                format.as_str(),
                "json" | "geojson" | "csv" | "kml" | "kmz"
            ));
        }
        assert!(
            loaded.len() >= 750,
            "expected generated CKAN open-resource catalog to remain at 750+ packages, got {}",
            loaded.len()
        );
    }

    #[test]
    fn generated_europa_packages_have_unique_valid_manifests() {
        let root =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data-sources/generated-europa");
        if !root.exists() {
            return;
        }
        let loaded = load_external_sources(&root);
        let mut ids = std::collections::HashSet::new();
        for source in &loaded {
            assert!(ids.insert(source.source.manifest().id.clone()));
            let format = &source
                .source
                .manifest()
                .data_source
                .as_ref()
                .unwrap()
                .format;
            assert!(matches!(
                format.as_str(),
                "json" | "geojson" | "csv" | "kml" | "kmz"
            ));
        }
        assert!(
            loaded.len() >= 500,
            "expected generated data.europa.eu catalog to remain at 500+ packages, got {}",
            loaded.len()
        );
    }

    #[test]
    fn all_source_packages_have_proper_names_and_semantic_visualizations() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data-sources");
        if !root.exists() {
            return;
        }
        let mut files = Vec::new();
        visit_manifest_files(&root, 0, &mut files);
        assert!(
            files.len() >= 21_500,
            "expected the integrated catalog to remain present, got {} packages",
            files.len()
        );
        let mut names = std::collections::HashSet::new();
        for file in files {
            let text = fs::read_to_string(&file).expect("manifest should be readable");
            let raw: Value = serde_json::from_str(&text).expect("manifest should be valid JSON");
            let trust = raw.get("trust").and_then(Value::as_str).unwrap_or("");
            assert!(
                matches!(trust, "built-in" | "verified" | "unverified"),
                "{} uses unsupported trust tier {}",
                file.display(),
                trust
            );
            let manifest: PluginManifest =
                serde_json::from_value(raw).expect("manifest should match the schema");
            let normalized_name: String = manifest
                .name
                .chars()
                .filter(|character| character.is_alphanumeric())
                .flat_map(char::to_lowercase)
                .collect();
            assert!(
                normalized_name.len() >= 3,
                "{} has an incomplete display name",
                file.display()
            );
            assert!(
                names.insert(normalized_name),
                "{} duplicates a human-facing source name",
                file.display()
            );
            let rendering = manifest
                .rendering
                .as_ref()
                .expect("every source package must declare rendering");
            assert_eq!(rendering.entity_type, "billboard");
            let icon = rendering
                .icon
                .as_ref()
                .expect("every source package must use a semantic icon");
            assert!(icon.starts_with("/icons/semantic/"));
            assert!(icon.ends_with(".png"));
            let icon_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../web")
                .join(icon.trim_start_matches('/'));
            assert!(
                icon_path.is_file(),
                "{} references missing icon {}",
                file.display(),
                icon
            );
            let scale = rendering
                .icon_scale
                .expect("semantic icons need explicit scale");
            assert!((0.3..=1.5).contains(&scale));
            assert!(rendering
                .color
                .as_deref()
                .is_some_and(|color| color.starts_with('#') && color.len() == 7));
        }
    }

    #[test]
    fn source_roots_split_with_platform_separator() {
        let roots = [
            PathBuf::from("data-sources"),
            PathBuf::from("extra-sources"),
        ];
        let joined = std::env::join_paths(roots.iter()).expect("paths should join");
        assert_eq!(source_root_paths(&joined), roots);
    }

    #[test]
    fn profile_matching_uses_path_components() {
        assert!(package_matches_profile(
            Path::new("data-sources/core/example/plugin.json"),
            &["core"]
        ));
        assert!(package_matches_profile(
            Path::new("data-sources/generated-arcgis/example/plugin.json"),
            &["arcgis"]
        ));
        assert!(package_matches_profile(
            Path::new("data-sources/core-team/example/plugin.json"),
            &["core"]
        ));
        assert!(!package_matches_profile(
            Path::new("data-sources/other/example/plugin.json"),
            &["core"]
        ));
        assert!(package_matches_profile(
            Path::new("data-sources/other/example/plugin.json"),
            &["all"]
        ));
    }

    #[cfg(windows)]
    #[test]
    fn profile_matching_accepts_windows_separators() {
        assert!(package_matches_profile(
            Path::new(r"data-sources\core\example\plugin.json"),
            &["core"]
        ));
        assert!(package_matches_profile(
            Path::new(r"C:\data\generated-arcgis\example\plugin.json"),
            &["arcgis"]
        ));
    }
}
