# MCAD Municipal Utility District

WorldWideView Rust data-source package for `arcgis.a7f60467ace5.l0`.

ArcGIS FeatureServer layer 'Municipal_Utility_District' from 'MCAD Municipal Utility District'. This dataset provides boundary information and attributes for Municipal Utility Districts (MUDs) within Montgomery County, sourced from the Montgomery Central Appraisal District. MUDs are special-purpose districts responsible for providing water, sewer, drainage, and other essential services to residents and businesses within their designated areas

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a7f60467ace5434089d8967055ceb1e1
- Service: https://services1.arcgis.com/PRoAPGnMSUqvTrzq/arcgis/rest/services/MunicipalUtilityDistrict/FeatureServer
- Layer: `Municipal_Utility_District` (`esriGeometryPolygon`)
- Owner: `GIS.Data_MOCO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
