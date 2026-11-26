# Map Viewer View — Microhabitat point

WorldWideView Rust data-source package for `arcgis.abac0236d667.l0`.

ArcGIS FeatureServer layer 'Microhabitat point' from 'Map Viewer View'. Data view used for the national education nature park Map Viewer mobile application. Final version for MVP delivered in August 2023. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=abac0236d66741bc8a630b1c7a581d23
- Service: https://services-eu1.arcgis.com/N7YlixcRxR5tv3qH/arcgis/rest/services/Map_Viewer_View/FeatureServer
- Layer: `Microhabitat point` (`esriGeometryPoint`)
- Owner: `dfeadmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
