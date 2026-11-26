# Road Closures active — Road Blocks

WorldWideView Rust data-source package for `arcgis.e7adb883d06e.l0`.

ArcGIS FeatureServer layer 'Road Blocks' from 'RoadClosures_active'. A feature layer view used to manage active, current road blocks, road closures with location affected, and detour routes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e7adb883d06e4a5e90efd9efcf8dc566
- Service: https://services6.arcgis.com/CTsBNAABsLr3KeH3/arcgis/rest/services/RoadClosures_active/FeatureServer
- Layer: `Road Blocks` (`esriGeometryPoint`)
- Owner: `riveroofpd`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
