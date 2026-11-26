# NOAA Voices Oral History Data — voicesData

WorldWideView Rust data-source package for `arcgis.13b51d03912f.l0`.

ArcGIS FeatureServer layer 'voicesData' from 'NOAA Voices Oral History Data'. This hosted feature layer plots the geographic location of the NOAA Voices program's oral history interviews. The interviews are displayed at the city level and associated metadata is shown in popups.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=13b51d03912f48918884340f55b00023
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/voicesData/FeatureServer
- Layer: `voicesData` (`esriGeometryPoint`)
- Owner: `zachary.t.mason_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
