# CMOR USDM 2024

WorldWideView Rust data-source package for `arcgis.44b975f015dc.l0`.

ArcGIS FeatureServer layer 'CMOR_USDM_2024' from 'CMOR_USDM_2024'. U.S. Drought Monitor 2024 maps for Condition Monitoring Observer Reports (CMOR). For more information visit: go.unl.edu/cmor_drought.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=44b975f015dc4560bcb64eb3edf89cb3
- Service: https://services5.arcgis.com/0OTVzJS4K09zlixn/arcgis/rest/services/CMOR_USDM_2024/FeatureServer
- Layer: `CMOR_USDM_2024` (`esriGeometryPolygon`)
- Owner: `SurveyPublisher-NDMC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
