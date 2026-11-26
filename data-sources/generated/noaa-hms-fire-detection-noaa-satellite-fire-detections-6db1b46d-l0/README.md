# NOAA HMS Fire Detection — NOAA Satellite Fire Detections

WorldWideView Rust data-source package for `arcgis.6db1b46d55dc.l0`.

ArcGIS FeatureServer layer 'NOAA_Satellite_Fire_Detections' from 'NOAA HMS Fire Detection'. NOAA Satellite Analysis Branch's daily analysis of satellite hotspot and fire locations for North America.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6db1b46d55dc4145b93d8eb8e525906c
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/NOAA_Satellite_Fire_Detections_(v1)/FeatureServer
- Layer: `NOAA_Satellite_Fire_Detections` (`esriGeometryPoint`)
- Owner: `NESDIS.SAB_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
