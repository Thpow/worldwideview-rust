# WSC Basins Stations — Combined Stations url WebMercator

WorldWideView Rust data-source package for `arcgis.5e6037767590.l0`.

ArcGIS FeatureServer layer 'CombinedStations_url_WebMercator' from 'WSC_BasinsStations_V2'. Drainage Basins, Stream Gauges (Pour Points) and Glacier Regions. Provided by Brian Menunous in January 2023.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5e60377675904c76ba78cc2dd8e07285
- Service: https://services1.arcgis.com/TLdVcW1aE8FOKj1g/arcgis/rest/services/WSC_BasinsStations_V2/FeatureServer
- Layer: `CombinedStations_url_WebMercator` (`esriGeometryPoint`)
- Owner: `will.mcinnes`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
