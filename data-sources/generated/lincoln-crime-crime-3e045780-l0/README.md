# Lincoln Crime

WorldWideView Rust data-source package for `arcgis.3e04578053b7.l0`.

ArcGIS FeatureServer layer 'crime' from 'Lincoln Crime'. Location of crimes in Lincoln, Nebraska

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3e04578053b745cba0dce482169b0f2a
- Service: https://services2.arcgis.com/j80Jz20at6Bi0thr/arcgis/rest/services/crime/FeatureServer
- Layer: `crime` (`esriGeometryPoint`)
- Owner: `Learn_ArcGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
