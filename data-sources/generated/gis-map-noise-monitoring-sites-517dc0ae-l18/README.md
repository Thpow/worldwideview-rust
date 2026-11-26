# GIS Map — noise monitoring sites

WorldWideView Rust data-source package for `arcgis.517dc0aecd32.l18`.

ArcGIS FeatureServer layer 'noise monitoring sites' from 'GIS_Map'. Laguna Beach GIS

- ArcGIS item: https://www.arcgis.com/home/item.html?id=517dc0aecd3244909bf9b71d02fcdaff
- Service: https://services9.arcgis.com/DPQ7yLDIWIyMUXzD/arcgis/rest/services/GIS_Map/FeatureServer
- Layer: `noise monitoring sites` (`esriGeometryPoint`)
- Owner: `cpappo_PW`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
