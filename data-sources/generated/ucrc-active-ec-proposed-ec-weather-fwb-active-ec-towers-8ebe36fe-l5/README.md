# UCRC Active EC, Proposed EC, Weather, FWB — Active EC Towers

WorldWideView Rust data-source package for `arcgis.8ebe36fe1b4d.l5`.

ArcGIS FeatureServer layer 'Active EC Towers' from 'UCRC Active EC, Proposed EC, Weather, FWB'. 8/30 Updates to active/proposed eddy covariance stations, proposed climate stations, and proposed field water balance pilot sites

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8ebe36fe1b4d4b67b8330868ef565227
- Service: https://services9.arcgis.com/eNX73FDxjlKFtCtH/arcgis/rest/services/UCRC_Edit_Updates/FeatureServer
- Layer: `Active EC Towers` (`esriGeometryPoint`)
- Owner: `Deanna.Semenyuk@jacobs.com_Jacobs`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
