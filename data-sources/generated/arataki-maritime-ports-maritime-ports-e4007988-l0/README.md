# Arataki — Maritime Ports

WorldWideView Rust data-source package for `arcgis.e40079883783.l0`.

ArcGIS FeatureServer layer 'Maritime Ports' from 'Arataki: Maritime Ports'. Maritime Ports Locations in New Zealand

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e400798837834f10a317073b7da5cfec
- Service: https://services.arcgis.com/CXBb7LAjgIIdcsPt/arcgis/rest/services/Maritime_Ports/FeatureServer
- Layer: `Maritime Ports` (`esriGeometryPoint`)
- Owner: `Publisher_NZTA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
