# CMOR Unified public — CMOR Unified

WorldWideView Rust data-source package for `arcgis.02507a1b7728.l0`.

ArcGIS FeatureServer layer 'CMOR_Unified' from 'CMOR_Unified_public'. Condition Monitoring Observer Reports on Drought (CMOR-Drought) is a nation-wide service provided by the National Drought Mitigation Center (NDMC), based at the University of Nebraska. CMOR includes photos and reports of drought-related conditions and impacts within the U.S., Puerto Rico, and the U.S. Virgin Islands. For more information visit: go.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=02507a1b772848b5b11c304e502ddab2
- Service: https://services5.arcgis.com/0OTVzJS4K09zlixn/arcgis/rest/services/CMOR_Unified_view/FeatureServer
- Layer: `CMOR_Unified` (`esriGeometryPoint`)
- Owner: `SurveyPublisher-NDMC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
