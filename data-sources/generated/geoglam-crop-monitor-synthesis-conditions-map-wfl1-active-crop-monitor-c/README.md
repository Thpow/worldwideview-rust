# Geoglam Crop Monitor Synthesis Conditions Map — Active Crop Monitor Countries Outline

WorldWideView Rust data-source package for `arcgis.a860208030e6.l0`.

ArcGIS FeatureServer layer 'Active Crop Monitor Countries Outline' from 'GEOGLAM Crop Monitor Synthesis Conditions Map_WFL1'. The latest crop conditions from the GEOGLAM AMIS and Early Warning Crop Monitor reports. Current crop conditions refer to the state of the crop during a given period in the growing season, relative to the average state over the previous five years as it relates to final expected yields. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a860208030e643a4ad7e4c916e94c1c7
- Service: https://services1.arcgis.com/qTQ6qYkHpxlu0G82/arcgis/rest/services/GEOGLAM_Crop_Monitor_Synthesis_Conditions_Map_WFL1/FeatureServer
- Layer: `Active Crop Monitor Countries Outline` (`esriGeometryPolygon`)
- Owner: `NASAHarvest_UofMD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
