# Little Rock Tornado — Damage Locations

WorldWideView Rust data-source package for `arcgis.9c0aa30a24a8.l0`.

ArcGIS FeatureServer layer 'Damage Locations' from 'Little Rock Tornado'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9c0aa30a24a84709879be85d5eae10d4
- Service: https://services5.arcgis.com/t2t1phUp5Bj3z8Lp/arcgis/rest/services/TornadoMap_WFL1/FeatureServer
- Layer: `Damage Locations` (`esriGeometryPoint`)
- Owner: `NISServiceAccount`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
