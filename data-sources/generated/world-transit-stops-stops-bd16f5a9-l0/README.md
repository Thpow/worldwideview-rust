# World Transit Stops: stops

WorldWideView Rust data-source package for `arcgis.bd16f5a9ce57.l0`.

ArcGIS FeatureServer layer 'stops' from 'World Transit Stops'. This feature view displays transit stops and stations. The layer uses data submitted through the Esri Community Maps program, USDOT, and publicly available datasets from agencies, municipalities and countries around the world. This dataset is updated monthly.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bd16f5a9ce574a14b5a68b65397b466e
- Service: https://services6.arcgis.com/4J5SL9a8ALg9oNpW/arcgis/rest/services/Transit_Stops_RC1/FeatureServer
- Layer: `stops` (`esriGeometryPoint`)
- Owner: `esri_transit`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
