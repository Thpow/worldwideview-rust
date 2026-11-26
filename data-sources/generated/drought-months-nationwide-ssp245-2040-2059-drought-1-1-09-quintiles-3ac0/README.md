# Drought 1 1 09 Quintiles (EPA GEO)

WorldWideView Rust data-source package for `arcgis.3ac032a00101.l0`.

ArcGIS FeatureServer layer 'Drought_1_1_09_Quintiles' from 'Drought Months Nationwide SSP245 2040-2059'. This SEGS content item depicts the count of months within the assessment period having a Standardized Precipitation-Evapotranspiration Index (SPEI) within the drought range (as defined by the U.S. Drought Monitor as less than -0.8), where the SPEI are calculated at the 6-month (SPEI-6) time scale, for all Block Groups in the continental U.S. These 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3ac032a0010148f9817e82dd6233bfe9
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/Drought_Months_Nationwide_SSP245_2040_2059/FeatureServer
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
