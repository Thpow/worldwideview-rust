# WDSG USGS Stream Gauges

WorldWideView Rust data-source package for `arcgis.449b24be97a9.l0`.

ArcGIS FeatureServer layer 'USGS Stream Gauges' from 'WDSG_USGS_Stream_Gauges'. USGS Stream Gauge points

- ArcGIS item: https://www.arcgis.com/home/item.html?id=449b24be97a949a88d385bc04ddada62
- Service: https://services.arcgis.com/R2OqRHzOVTbwcOgY/arcgis/rest/services/WDSG_USGS_Stream_Gauges/FeatureServer
- Layer: `USGS Stream Gauges` (`esriGeometryPoint`)
- Owner: `MWRDGC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
