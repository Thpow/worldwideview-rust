# Watershed Districts: Watershed_Districts

WorldWideView Rust data-source package for `arcgis.902a7bb8ea0a.l0`.

ArcGIS FeatureServer layer 'Watershed_Districts' from 'Watershed Districts'. The purpose of this dataset is to provide the public with the areal extents of the 14 watershed districts in Manitoba.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=902a7bb8ea0a41819499eff01a57f4f9
- Service: https://services.arcgis.com/mMUesHYPkXjaFGfS/arcgis/rest/services/Watershed_Districts/FeatureServer
- Layer: `Watershed_Districts` (`esriGeometryPolygon`)
- Owner: `Manitoba_Government`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
