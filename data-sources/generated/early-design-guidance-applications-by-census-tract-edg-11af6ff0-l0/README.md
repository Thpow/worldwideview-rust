# Early Design Guidance Applications by Census Tract — EDG

WorldWideView Rust data-source package for `arcgis.11af6ff0a71a.l0`.

ArcGIS FeatureServer layer 'EDG' from 'Early Design Guidance Applications by Census Tract'. THIS LAYER HAS BEEN DEPRECATED AND WILL BE REMOVED ON APRIL 1, 2026. Displacement risk indicator showing the number of Early Design Guidance building permits filed with the Seattle Department of Construction and Inspections (SDCI).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=11af6ff0a71a4303a5f9383454230816
- Service: https://services.arcgis.com/ZOyb2t4B0UYuYNYH/arcgis/rest/services/EDG/FeatureServer
- Layer: `EDG` (`esriGeometryPolygon`)
- Owner: `Planning_SeattleCityGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
