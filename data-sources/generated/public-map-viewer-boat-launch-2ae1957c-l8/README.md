# Public Map Viewer — Boat Launch

WorldWideView Rust data-source package for `arcgis.2ae1957cd3ea.l8`.

ArcGIS FeatureServer layer 'Boat Launch' from 'Public_Map_Viewer'. This map has been created with the intention of making this a public map viewer. The purpose is to give the poublic a user-friendly map that can be used to find information around Mason County

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2ae1957cd3ea4cd6b27e6cd112831ab0
- Service: https://services2.arcgis.com/jJDDJN0XbP5tQU8H/arcgis/rest/services/Public_Map_Viewer/FeatureServer
- Layer: `Boat Launch` (`esriGeometryPoint`)
- Owner: `MasonGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
