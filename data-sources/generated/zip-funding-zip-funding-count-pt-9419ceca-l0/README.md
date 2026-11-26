# Zip Funding — Zip Funding Count pt

WorldWideView Rust data-source package for `arcgis.9419ceca15cc.l0`.

ArcGIS FeatureServer layer 'Zip_Funding_Count_pt' from 'Zip_Funding'. The Zip_Funding dataset contains aggregated funding data by ZIP Code within Austin and Travis County, Texas. It is designed to illustrate the geographic distribution of public health funding allocations, identify areas impacted by budget changes, and support strategic planning and advocacy efforts. Each record represents a ZIP Code Tabulation Area 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9419ceca15cc4a69b4ee8f7c4a79ca08
- Service: https://services.arcgis.com/0L95CJ0VTaxqcmED/arcgis/rest/services/Zip_Funding/FeatureServer
- Layer: `Zip_Funding_Count_pt` (`esriGeometryPoint`)
- Owner: `APH_Administrator`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
