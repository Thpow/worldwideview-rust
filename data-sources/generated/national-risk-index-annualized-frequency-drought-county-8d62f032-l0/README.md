# National Risk Index Annualized Frequency Drought — County

WorldWideView Rust data-source package for `arcgis.8d62f0329a98.l0`.

ArcGIS FeatureServer layer 'County' from 'National Risk Index Annualized Frequency Drought'. The National Risk Index Annualized Frequency Drought feature layer includes annualized frequency data for Droughts at the county and Census tract level. The data are a subset of the National Risk Index, a dataset and online tool that helps to illustrate the communities most at risk for 18 natural hazards across the United States and territories.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8d62f0329a984141a97d1c9e86f081dd
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/National_Risk_Index_Annualized_Frequency_Drought/FeatureServer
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
