# Flight Paths

WorldWideView Rust data-source package for `arcgis.c56bf8076d5a.l1`.

ArcGIS FeatureServer layer 'Flight Paths' from 'AAM_20240918'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c56bf8076d5a4ebc9154e940542f3e62
- Service: https://services3.arcgis.com/O2D69KF7KJAcdYlc/arcgis/rest/services/AAM_20240918/FeatureServer
- Layer: `Flight Paths` (`esriGeometryPoint`)
- Owner: `a.sarno`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
