# Active TFRs (Verify) — TFRs Live polygons

WorldWideView Rust data-source package for `arcgis.09269b342dbc.l0`.

ArcGIS FeatureServer layer 'TFRs_Live_polygons' from 'Active TFRs (Verify)'. Active FAA TFRs, refreshed hourly from tfr.faa.gov GeoServer (TFR:V_TFR_LOC).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=09269b342dbc4b34ad7a51fc3d759717
- Service: https://services8.arcgis.com/EgeowfyanQ4YSOYg/arcgis/rest/services/TFRs_Live/FeatureServer
- Layer: `TFRs_Live_polygons` (`esriGeometryPolygon`)
- Owner: `mc_UrbanSky`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
