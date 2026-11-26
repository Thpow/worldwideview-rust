# CSPI DataCall AllData — CSPI Project Rollup

WorldWideView Rust data-source package for `arcgis.4dcfec9cc952.l0`.

ArcGIS FeatureServer layer 'CSPI_PROJECT_ROLLUP' from 'CSPI_DataCall_AllData'. This feature service holds all of the CSPI data collected. This is the data source that fuels the main CSPI application available. All data available in this web service is releasable to the public.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4dcfec9cc9524526afd54ee2efe32d68
- Service: https://services7.arcgis.com/n1YM8pTrFmm7L4hs/arcgis/rest/services/CSPI_DataCall_AllData/FeatureServer
- Layer: `CSPI_PROJECT_ROLLUP` (`esriGeometryPoint`)
- Owner: `usace_sam_rd3`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
