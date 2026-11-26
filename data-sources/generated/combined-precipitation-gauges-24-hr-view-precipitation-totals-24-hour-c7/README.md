# Combined Precipitation Gauges 24 hr view — Precipitation Totals 24 hour

WorldWideView Rust data-source package for `arcgis.c788846f7031.l0`.

ArcGIS FeatureServer layer 'Precipitation Totals 24 hour' from 'Combined_Precipitation_Gauges_24_hr_view'. Combined USGS and MADIS gauge readings for the last 24 hours. Metrological Assimilations Data Ingestion System MADIS ingests data files from NOAA data sources and non-NOAA data providers, decodes the data and then encodes all of the observational data into a common format with uniform observation units and time stamps.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c788846f70314d0f954c33372ccff0c0
- Service: https://services.arcgis.com/5ZjkDcAQQjFnTEkh/arcgis/rest/services/Combined_Precipitation_Gauges_24_hr_view/FeatureServer
- Layer: `Precipitation Totals 24 hour` (`esriGeometryPoint`)
- Owner: `esriadmin@wilco.org_WILCO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
