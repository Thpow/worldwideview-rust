# parks Snow Ice2 — SnowIce Roads

WorldWideView Rust data-source package for `arcgis.80f384b71f0d.l0`.

ArcGIS FeatureServer layer 'SnowIce_Roads' from 'parksSnowIce2'. Manhattan Parks snow and ice removal priorities for winter 2014-2015

- ArcGIS item: https://www.arcgis.com/home/item.html?id=80f384b71f0d47919b0dadaa08c97fc1
- Service: https://services.arcgis.com/rFQQFFw3jz8ox3VY/arcgis/rest/services/parksSnowIce2/FeatureServer
- Layer: `SnowIce_Roads` (`esriGeometryPolyline`)
- Owner: `martinson.manhattan`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
