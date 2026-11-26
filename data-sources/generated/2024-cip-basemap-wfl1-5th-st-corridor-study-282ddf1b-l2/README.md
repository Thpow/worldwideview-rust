# 2024 CIP Basemap — 5th St Corridor Study

WorldWideView Rust data-source package for `arcgis.282ddf1bcd03.l2`.

ArcGIS FeatureServer layer '5th_St_Corridor_Study' from '2024_CIP_Basemap_WFL1'. 2024 Capital Improvement Basemap

- ArcGIS item: https://www.arcgis.com/home/item.html?id=282ddf1bcd0341bab6f6ad38c8543a50
- Service: https://services3.arcgis.com/ccRMrVzOSHBUG6X2/arcgis/rest/services/2024_CIP_Basemap_WFL1/FeatureServer
- Layer: `5th_St_Corridor_Study` (`esriGeometryPolyline`)
- Owner: `jbeard@marysvilleohio.org_Marysville`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
