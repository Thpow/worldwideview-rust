# CMOR 2022 Public — surveyPoint

WorldWideView Rust data-source package for `arcgis.abcccb0b8325.l0`.

ArcGIS FeatureServer layer 'surveyPoint' from 'CMOR 2022_Public'. National Drought Mitigation Center (NDMC) drought impact tool: Condition Monitoring Observer Reports (CMOR). For more information visit: go.unl.edu/cmor_drought.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=abcccb0b83254ca28f647c73034a2e96
- Service: https://services5.arcgis.com/0OTVzJS4K09zlixn/arcgis/rest/services/CMOR_2022_Public/FeatureServer
- Layer: `surveyPoint` (`esriGeometryPoint`)
- Owner: `SurveyPublisher-NDMC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
