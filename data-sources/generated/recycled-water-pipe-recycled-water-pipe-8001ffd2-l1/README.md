# Recycled_Water_Pipe: Recycled Water Pipe

WorldWideView Rust data-source package for `arcgis.8001ffd22151.l1`.

ArcGIS FeatureServer layer 'Recycled Water Pipe' from 'Recycled_Water_Pipe'. The layer shows the approximate location of recycled water pipes on the Gold Coast.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8001ffd2215143789ce67c3aa0d3e97a
- Service: https://services.arcgis.com/3vStCH7NDoBOZ5zn/arcgis/rest/services/Recycled_Water_Pipe/FeatureServer
- Layer: `Recycled Water Pipe` (`esriGeometryPolyline`)
- Owner: `opendata_goldcoast`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
