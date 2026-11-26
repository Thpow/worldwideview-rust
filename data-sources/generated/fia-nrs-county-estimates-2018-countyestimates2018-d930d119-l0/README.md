# FIA NRS County Estimates 2018

WorldWideView Rust data-source package for `arcgis.d930d1194e73.l0`.

ArcGIS FeatureServer layer 'countyEstimates2018' from 'FIA_NRS_County_Estimates_2018'. County-level estimates of 2018 Forest and Timber Land Area, Volume, Growth, Removals, Mortality, Biomass, and Carbon derived from EVALIDator localized to...

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d930d1194e73413da9045fc973ea55e8
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/countyEstimates2018/FeatureServer
- Layer: `countyEstimates2018` (`esriGeometryPolygon`)
- Owner: `USFS_NRS_FIA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
