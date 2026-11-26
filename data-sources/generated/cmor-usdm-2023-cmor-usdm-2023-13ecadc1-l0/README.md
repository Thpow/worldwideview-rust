# CMOR USDM 2023

WorldWideView Rust data-source package for `arcgis.13ecadc1c1af.l0`.

ArcGIS FeatureServer layer 'CMOR_USDM_2023' from 'CMOR_USDM_2023'. U.S. Drought Monitor 2023 maps for Condition Monitoring Observer Reports (CMOR). For more information visit: go.unl.edu/cmor_drought.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=13ecadc1c1af4c9491560669ed8aefa1
- Service: https://services5.arcgis.com/0OTVzJS4K09zlixn/arcgis/rest/services/CMOR_USDM_2023/FeatureServer
- Layer: `CMOR_USDM_2023` (`esriGeometryPolygon`)
- Owner: `SurveyPublisher-NDMC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
