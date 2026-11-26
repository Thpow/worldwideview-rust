# Map project — temp point

WorldWideView Rust data-source package for `arcgis.fdae22dbac98.l1`.

ArcGIS FeatureServer layer 'temp_point' from 'Map_project_WFL1'. Project Carlos Carroza

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fdae22dbac9841b28839ebd6dd928791
- Service: https://services1.arcgis.com/B4MnusZHL3vmqU3t/arcgis/rest/services/Map_project_WFL1/FeatureServer
- Layer: `temp_point` (`esriGeometryPoint`)
- Owner: `GIS_Carro`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
