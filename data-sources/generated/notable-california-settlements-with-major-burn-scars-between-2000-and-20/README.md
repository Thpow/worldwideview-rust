# Bay Area

WorldWideView Rust data-source package for `arcgis.a92089d509f7.l0`.

ArcGIS FeatureServer layer 'Bay Area' from 'Notable California Settlements with Major Burn Scars Between 2000 and 2025'. Data provided via multiple agencies including; U.S. Census Bureau, CalTrans, USFS, CDF and other local agencies. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a92089d509f744fb938a9e49cb7b286b
- Service: https://services3.arcgis.com/0OPQIK59PJJqLK0A/arcgis/rest/services/Notable_California_Settlements_with_Major_Burn_Scars_Between_2000_and_2025/FeatureServer
- Layer: `Bay Area` (`esriGeometryPoint`)
- Owner: `jkbranom_asu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
