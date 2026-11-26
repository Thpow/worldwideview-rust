# NDMC DIR public — NDMC DIR

WorldWideView Rust data-source package for `arcgis.668f03c3c702.l0`.

ArcGIS FeatureServer layer 'NDMC_DIR' from 'NDMC DIR public'. The National Drought Mitigation Center (NDMC) Drought Impact Reporter (DIR) drought impacts recorded for states, counties, and cities. For drought impact data and assessments, please see the Drought Impacts Toolkit (https://droughtimpacts.unl.edu/Tools.aspx).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=668f03c3c7024c96b550edb692d1a2bc
- Service: https://services5.arcgis.com/0OTVzJS4K09zlixn/arcgis/rest/services/NDMC_DIR_view/FeatureServer
- Layer: `NDMC_DIR` (`esriGeometryPolygon`)
- Owner: `SurveyPublisher-NDMC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
