# Water Balance Grid 30yr

WorldWideView Rust data-source package for `arcgis.7fde42da1f51.l0`.

ArcGIS FeatureServer layer 'Water_Balance_Grid_30yr' from 'Water Balance Grid 30yr'. This 100 m grid compiles data from the precipitation, recharge, runoff and evapotranspiration raster grids. These water balance layers were built from a 30 year model run.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7fde42da1f514656a99ce7fbfe6d7f20
- Service: https://services1.arcgis.com/d0ZCwU7eGKVeNiEE/arcgis/rest/services/Water_Balance_Grid_30yr/FeatureServer
- Layer: `Water_Balance_Grid_30yr` (`esriGeometryPolygon`)
- Owner: `trca_d.macleod`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
