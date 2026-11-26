# NTIA Broadband Infrastructure Program

WorldWideView Rust data-source package for `arcgis.9eecd2aa42c8.l20`.

ArcGIS FeatureServer layer 'NTIA_02032023_a2' from 'NTIA Broadband Infrastructure Program'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9eecd2aa42c840198356a4efa82cc388
- Service: https://services5.arcgis.com/PjFRbPV3Hm80T9nj/arcgis/rest/services/NTIA_02032023_a/FeatureServer
- Layer: `NTIA_02032023_a2` (`esriGeometryPolygon`)
- Owner: `brennon.harper_LA_DOA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
