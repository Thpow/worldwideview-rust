# NCDOT Traffic Analysis PTC Short-Term Volume — Traffic Analysis PTC

WorldWideView Rust data-source package for `arcgis.fecbfc137ed7.l0`.

ArcGIS FeatureServer layer 'Traffic_Analysis_PTC' from 'NCDOT Traffic Analysis PTC Short-Term Volume'. The NCDOT Traffic Analysis PTC Short-Term Volume featutre layer service provides representative location points for the current Seasonal Factor and Axle Factor Groups values to be used with Traffic Survey’s published Seasonal Factor table found here: https://connect.ncdot.gov/resources/State-Mapping/Pages/Traffic-Monitoring-Reports-Statistics.aspx 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fecbfc137ed741b1b87e1b58c6a04eb1
- Service: https://services.arcgis.com/NuWFvHYDMVmmxMeM/arcgis/rest/services/Traffic_Analysis_PTC/FeatureServer
- Layer: `Traffic_Analysis_PTC` (`esriGeometryPoint`)
- Owner: `TrafficSurvey.NCDOT.GOV`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
