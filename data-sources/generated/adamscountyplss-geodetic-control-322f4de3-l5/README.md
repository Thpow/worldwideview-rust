# Adams County PLSS — Geodetic Control

WorldWideView Rust data-source package for `arcgis.322f4de3998e.l5`.

ArcGIS FeatureServer layer 'Geodetic Control' from 'AdamsCountyPLSS'. This layer represents all of Adams County's PLSS data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=322f4de3998e4caa810716d893c0209c
- Service: https://services5.arcgis.com/cmcEK45KcVMmaCd7/arcgis/rest/services/AdamsCountyPLSS/FeatureServer
- Layer: `Geodetic Control` (`esriGeometryPoint`)
- Owner: `gis@co.adams.wi.us`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
