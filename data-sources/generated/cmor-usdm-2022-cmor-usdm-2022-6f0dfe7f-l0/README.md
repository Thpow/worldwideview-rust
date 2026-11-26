# CMOR USDM 2022

WorldWideView Rust data-source package for `arcgis.6f0dfe7f9b66.l0`.

ArcGIS FeatureServer layer 'CMOR_USDM_2022' from 'CMOR_USDM_2022'. U.S. Drought Monitor 2022 maps for Condition Monitoring Observer Reports (CMOR). For more information visit: go.unl.edu/cmor_drought.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6f0dfe7f9b664bd6881eb4640c293a2c
- Service: https://services5.arcgis.com/0OTVzJS4K09zlixn/arcgis/rest/services/CMOR_USDM_2022/FeatureServer
- Layer: `CMOR_USDM_2022` (`esriGeometryPolygon`)
- Owner: `SurveyPublisher-NDMC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
