# Satellite (VIIRS) Thermal Hotspots and Fire Activity (W218511810@student.hccs.edu HCCS)

WorldWideView Rust data-source package for `arcgis.4d30cc337b7d.l0`.

ArcGIS FeatureServer layer 'Satellite (VIIRS) Thermal Hotspots and Fire Activity' from 'Satellite (VIIRS) Thermal Hotspots and Fire Activity'. This web map visualized Global Thermal activity detected by the VIIRS sensors on the NOAA/NASA Suomi NPP, NOAA-20, and NOAA-21 satellites during the last 7 days. Time period shows wildfires from a few hours ago up to the past 7 days. The area shown is a world map view. Each pixel is less than or equal to 375 meters high and wide. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4d30cc337b7d49ffb5ab00820adb0c87
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Satellite_VIIRS_Thermal_Hotspots_and_Fire_Activity/FeatureServer
- Layer: `Satellite (VIIRS) Thermal Hotspots and Fire Activity` (`esriGeometryPoint`)
- Owner: `W218511810@student.hccs.edu_HCCS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
