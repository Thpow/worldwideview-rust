# Trails and Recreation Layer View for TMK website — Campgrounds

WorldWideView Rust data-source package for `arcgis.c75fea1947b5.l1`.

ArcGIS FeatureServer layer 'Campgrounds' from 'Trails and Recreation Layer View for TMK website'. A map of the trails and recreation in Tillamook County, OR.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c75fea1947b54461b1fa1bde1095f3b1
- Service: https://services5.arcgis.com/6o8eeGJT1G7WaCl9/arcgis/rest/services/Trails_and_Recreation_Layer_View_for_TMK_website/FeatureServer
- Layer: `Campgrounds` (`esriGeometryPoint`)
- Owner: `TCVA_ARCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
