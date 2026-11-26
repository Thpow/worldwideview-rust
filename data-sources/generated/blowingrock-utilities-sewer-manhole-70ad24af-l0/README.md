# BlowingRock Utilities — Sewer Manhole

WorldWideView Rust data-source package for `arcgis.70ad24af6d01.l0`.

ArcGIS FeatureServer layer 'Sewer Manhole' from 'BlowingRock_Utilities'. Town of Blowing Rock municipal sewer system, municipal water system and stormwater infrastructure. This data is published for the Town's ArcGIS Online web application on the Town's website. It is intended for Town staff and the public

- ArcGIS item: https://www.arcgis.com/home/item.html?id=70ad24af6d01420997f718a928fd0fa3
- Service: https://services5.arcgis.com/qWbsNTne6eidnUv9/arcgis/rest/services/BlowingRock_Utilities/FeatureServer
- Layer: `Sewer Manhole` (`esriGeometryPoint`)
- Owner: `BRPlanner`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
