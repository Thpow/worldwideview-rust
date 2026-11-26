# Drought 1 1 09 Quintiles

WorldWideView Rust data-source package for `arcgis.f7f9e479e0ad.l0`.

ArcGIS FeatureServer layer 'Drought_1_1_09_Quintiles' from 'Drought Months Nationwide Historical 1995-2014'. This SEGS content item depicts the count of months within the assessment period having a Standardized Precipitation-Evapotranspiration Index (SPEI) within the drought range (as defined by the U.S. Drought Monitor as less than -0.8), where the SPEI are calculated at the 6-month (SPEI-6) time scale, for all Block Groups in the continental U.S. These 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f7f9e479e0ad4b5194a6286aa3903264
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/Drought_Months_Nationwide_Historical_1995_2014/FeatureServer
- Layer: `Drought_1_1_09_Quintiles` (`esriGeometryPolygon`)
- Owner: `EPA_GEO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
