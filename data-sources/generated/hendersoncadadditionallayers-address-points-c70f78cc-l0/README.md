# Henderson CAD Additional Layers — Address Points

WorldWideView Rust data-source package for `arcgis.c70f78ccf3cd.l0`.

ArcGIS FeatureServer layer 'Address Points' from 'HendersonCADAdditionalLayers'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c70f78ccf3cd4b6bba01af8cc037ad6c
- Service: https://services7.arcgis.com/4x7oelC9W8TNucjG/arcgis/rest/services/HendersonCADAdditionalLayers/FeatureServer
- Layer: `Address Points` (`esriGeometryPoint`)
- Owner: `bis_HendersonCAD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
