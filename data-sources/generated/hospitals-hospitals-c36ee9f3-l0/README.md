# Hospitals (NWS.CYS noaa)

WorldWideView Rust data-source package for `arcgis.c36ee9f32a1e.l0`.

ArcGIS FeatureServer layer 'Hospitals' from 'Hospitals'. Locations of Hospitals across the United States per HIFLD sources. Data downloaded at: https://hifld-geoplatform.opendata.arcgis.com/

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c36ee9f32a1e4ce380f5ab0341ba20fa
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Hospitals/FeatureServer
- Layer: `Hospitals` (`esriGeometryPoint`)
- Owner: `NWS.CYS_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
