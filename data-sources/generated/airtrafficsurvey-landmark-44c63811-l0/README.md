# Air Traffic Survey — Landmark

WorldWideView Rust data-source package for `arcgis.44c6381188cf.l0`.

ArcGIS FeatureServer layer 'Landmark' from 'AirTrafficSurvey'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=44c6381188cf4d2fbc93150c1a7f5aa5
- Service: https://services7.arcgis.com/B9LRGJ5x7H5vvidb/arcgis/rest/services/AirTrafficSurvey/FeatureServer
- Layer: `Landmark` (`esriGeometryPoint`)
- Owner: `JUBAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
