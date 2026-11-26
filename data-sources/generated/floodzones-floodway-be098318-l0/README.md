# FloodZones — Floodway

WorldWideView Rust data-source package for `arcgis.be09831863cd.l0`.

ArcGIS FeatureServer layer 'Floodway' from 'FloodZones'. Flood Zones

- ArcGIS item: https://www.arcgis.com/home/item.html?id=be09831863cd468da940d2098b0a3bf1
- Service: https://services1.arcgis.com/23uf7jKvz6SRPFWJ/arcgis/rest/services/FloodZones/FeatureServer
- Layer: `Floodway` (`esriGeometryPolygon`)
- Owner: `szoellers`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
