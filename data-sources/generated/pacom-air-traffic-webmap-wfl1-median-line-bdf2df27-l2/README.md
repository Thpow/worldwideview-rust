# PACOM Air Traffic Webmap — Median Line

WorldWideView Rust data-source package for `arcgis.bdf2df270b28.l2`.

ArcGIS FeatureServer layer 'Median Line' from 'PACOM Air Traffic Webmap_WFL1'. Webmap monitoring Chinese and Civilian air traffic in PACOM

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bdf2df270b2847978c14c34bfb87d10d
- Service: https://services7.arcgis.com/d8AvJ4L9dv7mDFsa/arcgis/rest/services/PACOM_Air_Traffic_Webmap_WFL1/FeatureServer
- Layer: `Median Line` (`esriGeometryPolyline`)
- Owner: `mmunson_velocity_gbd`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
