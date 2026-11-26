# Cyclone IOTA

WorldWideView Rust data-source package for `arcgis.0261cb3d4d35.l0`.

ArcGIS FeatureServer layer 'Shape_1000743_21_POINT' from 'Cyclone_IOTA'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0261cb3d4d354b8dbdf2e02fcb04f904
- Service: https://services6.arcgis.com/FOpKVa3lodpsr4bR/arcgis/rest/services/Cyclone_IOTA/FeatureServer
- Layer: `Shape_1000743_21_POINT` (`esriGeometryPoint`)
- Owner: `RCRC_Climate_Centre`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
