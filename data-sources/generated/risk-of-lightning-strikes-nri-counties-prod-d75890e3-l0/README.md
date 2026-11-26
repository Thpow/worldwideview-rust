# Risk of Lightning Strikes — NRI Counties Prod

WorldWideView Rust data-source package for `arcgis.d75890e30d5b.l0`.

ArcGIS FeatureServer layer 'NRI_Counties_Prod' from 'Risk of Lightning Strikes'. This layer features the risk of lightning strikes from the 2023 National Risk Index at the county level. The National Risk Index data helps to illustrate the communities most at risk for 18 natural hazards across the United States and territories.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d75890e30d5b4ef484c59c1591c50711
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/National_Risk_Index_Counties/FeatureServer
- Layer: `NRI_Counties_Prod` (`esriGeometryPolygon`)
- Owner: `chloe_trubel`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
