# Drought Map

WorldWideView Rust data-source package for `arcgis.c46a2e9d4a80.l2`.

ArcGIS FeatureServer layer 'USDM_20230919' from 'Drought Map_WFL1'. drought monitor progression

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c46a2e9d4a80421696ba71183930e388
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/Drought_Map_WFL1/FeatureServer
- Layer: `USDM_20230919` (`esriGeometryPolygon`)
- Owner: `USFSRegion08_KisatchieNF`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
