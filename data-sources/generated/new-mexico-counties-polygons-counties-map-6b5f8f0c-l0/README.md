# New Mexico Counties (Polygons) — Counties Map

WorldWideView Rust data-source package for `arcgis.6b5f8f0c345b.l0`.

ArcGIS FeatureServer layer 'Counties_Map' from 'New Mexico Counties (Polygons)'. A feature layer showing all New Mexico counties in New Mexico with additional data for NMDHSEM to utilize.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6b5f8f0c345b4dc384937313cec00d3f
- Service: https://services1.arcgis.com/yuDfGMaoVTcDkkTj/arcgis/rest/services/Counties_Map/FeatureServer
- Layer: `Counties_Map` (`esriGeometryPolygon`)
- Owner: `admin_nmdhsem`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
