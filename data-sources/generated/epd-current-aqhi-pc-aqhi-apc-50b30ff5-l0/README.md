# EPD Current AQHI PC — AQHI APC

WorldWideView Rust data-source package for `arcgis.50b30ff559ad.l0`.

ArcGIS FeatureServer layer 'AQHI_APC' from 'EPD_Current_AQHI_PC'. This data contains past 24 hours pollutant concentration in micrograms per cubic meter of air. The information is collected at various Air Quality Monitoring Stations where NO2 (nitrogen dioxide), O3 (ozone), SO2 (sulphur dioxide), CO (carbon monoxid

- ArcGIS item: https://www.arcgis.com/home/item.html?id=50b30ff559ad4a8eba4499e5d333a942
- Service: https://services3.arcgis.com/6j1KwZfY2fZrfNMR/arcgis/rest/services/EPD_Current_AQHI_PC/FeatureServer
- Layer: `AQHI_APC` (`esriGeometryPoint`)
- Owner: `esrichinahk`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
