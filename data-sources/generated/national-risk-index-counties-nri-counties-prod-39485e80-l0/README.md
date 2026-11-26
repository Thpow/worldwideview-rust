# National Risk Index Counties — NRI Counties Prod

WorldWideView Rust data-source package for `arcgis.39485e8035d4.l0`.

ArcGIS FeatureServer layer 'NRI_Counties_Prod' from 'National Risk Index Counties'. The National Risk Index Counties feature layer contains county-level data for the Risk Index, Expected Annual Loss, Social Vulnerability, and Community Resilience. The National Risk Index data helps to illustrate the communities most at risk for 18 natural hazards across the United States and territories.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=39485e8035d446a5bff03259508ae355
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/National_Risk_Index_Counties/FeatureServer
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
