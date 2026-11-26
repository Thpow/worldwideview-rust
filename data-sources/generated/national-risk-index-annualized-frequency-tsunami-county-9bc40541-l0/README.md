# National Risk Index Annualized Frequency Tsunami — County

WorldWideView Rust data-source package for `arcgis.9bc40541af53.l0`.

ArcGIS FeatureServer layer 'County' from 'National Risk Index Annualized Frequency Tsunami'. The National Risk Index Annualized Frequency Tsunami feature layer includes annualized frequency data for Tsunamis at the county and Census tract level. The data are a subset of the National Risk Index, a dataset and online tool that helps to illustrate the communities most at risk for 18 natural hazards across the United States and territories.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9bc40541af5349ad842665e4ad62fe55
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/National_Risk_Index_Annualized_Frequency_Tsunami/FeatureServer
- Layer: `County` (`esriGeometryPolygon`)
- Owner: `FEMA_NationalRiskIndex`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
