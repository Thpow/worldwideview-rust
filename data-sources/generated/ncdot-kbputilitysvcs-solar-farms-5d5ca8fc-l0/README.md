# NCDOT KBP Utility Svcs — Solar farms

WorldWideView Rust data-source package for `arcgis.5d5ca8fc39b9.l0`.

ArcGIS FeatureServer layer 'Solar_farms' from 'NCDOT_KBPUtilitySvcs'. This group of feature layers supports the NCDOT U.S. 70 Kinston Bypass (R-2553) Study Data Viewer. This feature group, Utility Services, consists of water/wastewater treatment facilities, landfills, recycling sites, solar farms, power transmission lines, natural gas lines, water distribution service areas, and sewer service areas that were located 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5d5ca8fc39b94da5942de4e8e00e58e8
- Service: https://services.arcgis.com/NuWFvHYDMVmmxMeM/arcgis/rest/services/NCDOT_KBPUtilitySvcs/FeatureServer
- Layer: `Solar_farms` (`esriGeometryPoint`)
- Owner: `EAU.NCDOT.GOV`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
