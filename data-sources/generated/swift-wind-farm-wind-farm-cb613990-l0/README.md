# Swift Wind Farm

WorldWideView Rust data-source package for `arcgis.cb6139902e02.l0`.

ArcGIS FeatureServer layer 'Wind_Farm' from 'Swift Wind Farm'. The extent of the proposed Swift Wind Farm.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cb6139902e02422e8a2e9070b2a3b934
- Service: https://services2.arcgis.com/j80Jz20at6Bi0thr/arcgis/rest/services/Wind_Farm/FeatureServer
- Layer: `Wind_Farm` (`esriGeometryPolygon`)
- Owner: `Learn_ArcGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
