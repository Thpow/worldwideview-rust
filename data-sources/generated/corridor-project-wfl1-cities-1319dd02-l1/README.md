# Corridor Project — cities

WorldWideView Rust data-source package for `arcgis.1319dd029f3f.l1`.

ArcGIS FeatureServer layer 'cities' from 'Corridor Project_WFL1'. Completed for lab 3 and final of Advanced GIS

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1319dd029f3f40e08d11f4a2f5a854aa
- Service: https://services6.arcgis.com/IX0rbbPRMd0YfCJN/arcgis/rest/services/Corridor_Project_WFL1/FeatureServer
- Layer: `cities` (`esriGeometryPoint`)
- Owner: `mtadesse`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
