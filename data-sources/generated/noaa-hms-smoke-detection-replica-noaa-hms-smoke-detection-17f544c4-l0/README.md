# NOAA HMS Smoke Detection Replica — NOAA HMS Smoke Detection

WorldWideView Rust data-source package for `arcgis.17f544c411d5.l0`.

ArcGIS FeatureServer layer 'NOAA_HMS_Smoke_Detection' from 'NOAA_HMS_Smoke_Detection_Replica'. Replica of HMS Smoke Detection layer processed through FME in order to include current and previous day's smoke polygons. NOAA's published current layer has no smoke polygons are available during the window when previous day has been archived but current day has not been uploaded. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=17f544c411d54203bb60a98c146adc26
- Service: https://services2.arcgis.com/r6iFVcMJeA4kB4GC/arcgis/rest/services/NOAA_HMS_Smoke_Detection_Replica/FeatureServer
- Layer: `NOAA_HMS_Smoke_Detection` (`esriGeometryPolygon`)
- Owner: `Meghan.Wierschke_iowadnr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
