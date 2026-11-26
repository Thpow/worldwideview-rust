# West Virginia NEW2 — oil gas wells

WorldWideView Rust data-source package for `arcgis.f80e98596033.l0`.

ArcGIS FeatureServer layer 'oil_gas_wells' from 'WestVirginiaNEW2'. This is an oil and gas map of the state of West Virginia featuring oil and gas well locations with relevant information, a generalized location laye, and oil and gas well laterals where applicable.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f80e9859603344768add68dba317b2da
- Service: https://services.arcgis.com/jDGuO8tYggdCCnUJ/arcgis/rest/services/WestVirginiaNEW2/FeatureServer
- Layer: `oil_gas_wells` (`esriGeometryPoint`)
- Owner: `FracTrackerAlliance`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
