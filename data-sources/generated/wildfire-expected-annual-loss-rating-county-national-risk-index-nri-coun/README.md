# Wildfire Expected Annual Loss Rating, County, National Risk Index — NRI Counties Prod

WorldWideView Rust data-source package for `arcgis.597c321c0bc0.l0`.

ArcGIS FeatureServer layer 'NRI_Counties_Prod' from 'Wildfire Expected Annual Loss Rating, County, National Risk Index'. The Wildfire Expected Annual Loss Rating, County, National Risk Index view feature layer contains Expected Annual Loss data for wildfire at the county level. The data are a subset of the National Risk Index data, a dataset that helps to illustrate the communities most at risk for 18 natural hazards across the United States and territories.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=597c321c0bc0480aa3d051df80ea4598
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/National_Risk_Index_County_Wildfire_Expected_Annual_Loss_Rating/FeatureServer
- Layer: `NRI_Counties_Prod` (`esriGeometryPolygon`)
- Owner: `FEMA_NationalRiskIndex`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
