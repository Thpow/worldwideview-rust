# Soil Moisture Averages — Soil Moisture Change Clip Averages

WorldWideView Rust data-source package for `arcgis.8b3472dfb07e.l0`.

ArcGIS FeatureServer layer 'SoilMoistureChange_ClipAverages' from 'SoilMoisture_Averages'. Soil Moisture Change. NCEP Reanalysis data provided by the NOAA/OAR/ESRL PSD, Boulder, Colorado, USA, from their website at http://www.esrl.noaa.gov/psd. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8b3472dfb07e425a870b0a70c51b1a84
- Service: https://services1.arcgis.com/hLJbHVT9ZrDIzK0I/arcgis/rest/services/SoilMoisture_Averages/FeatureServer
- Layer: `SoilMoistureChange_ClipAverages` (`esriGeometryPoint`)
- Owner: `lbennett_analysis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
