# Basic layers — Main Roads

WorldWideView Rust data-source package for `arcgis.358fd65a3d75.l2`.

ArcGIS FeatureServer layer 'Main Roads' from 'Basic_layers'. City of Hope Arkansas streets and city limits

- ArcGIS item: https://www.arcgis.com/home/item.html?id=358fd65a3d754f6f83979e7943492d73
- Service: https://services5.arcgis.com/RVMSajYQji1bjmZ4/arcgis/rest/services/Basic_layers/FeatureServer
- Layer: `Main Roads` (`esriGeometryPolyline`)
- Owner: `hopegis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
