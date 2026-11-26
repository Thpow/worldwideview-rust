# World Lightning Data

WorldWideView Rust data-source package for `arcgis.bb4ac4307d5f.l0`.

ArcGIS FeatureServer layer 'World_Lightning_Data' from 'World_Lightning_Data'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bb4ac4307d5f4dadb93ef1c236f6e8f4
- Service: https://services1.arcgis.com/RCT9RCgW4FY2e7Dk/arcgis/rest/services/World_Lightning_Data/FeatureServer
- Layer: `World_Lightning_Data` (`esriGeometryPoint`)
- Owner: `amere003_ucr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
