# National Risk Index Census Tracts — NRI Census Tracts Prod

WorldWideView Rust data-source package for `arcgis.9da4eeb93654.l0`.

ArcGIS FeatureServer layer 'NRI_CensusTracts_Prod' from 'National Risk Index Census Tracts'. The National Risk Index Census Tracts feature layer contains Census tract-level data for the Risk Index, Expected Annual Loss, Social Vulnerability, and Community Resilience. The National Risk Index data helps to illustrate the communities most at risk for 18 natural hazards across the United States and territories.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9da4eeb936544335a6db0cd7a8448a51
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/National_Risk_Index_Census_Tracts/FeatureServer
- Layer: `NRI_CensusTracts_Prod` (`esriGeometryPolygon`)
- Owner: `FEMA_NationalRiskIndex`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
