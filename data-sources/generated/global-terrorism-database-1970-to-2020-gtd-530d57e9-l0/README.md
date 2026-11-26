# GTD

WorldWideView Rust data-source package for `arcgis.530d57e9f626.l0`.

ArcGIS FeatureServer layer 'GTD' from 'Global Terrorism Database - 1970 to 2020'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=530d57e9f6264d65861720fce87652af
- Service: https://services6.arcgis.com/OO2s4OoyCZkYJ6oE/arcgis/rest/services/New_File_Geodatabase_gdb/FeatureServer
- Layer: `GTD` (`esriGeometryPoint`)
- Owner: `dg154@nyu.edu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
