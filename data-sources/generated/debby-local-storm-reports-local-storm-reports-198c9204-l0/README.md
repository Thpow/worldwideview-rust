# Debby Local Storm Reports

WorldWideView Rust data-source package for `arcgis.198c9204f03f.l0`.

ArcGIS FeatureServer layer 'Local Storm Reports' from 'Debby Local Storm Reports'. Local Storm Reports (LSRs) from the National Weather Service for floods and flash floods associated with the remnants of Hurricane Debby in the Mid-Atlantic on August 9, 2024.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=198c9204f03f41fb9dacd2203d696465
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Debby_Local_Storm_Reports_Reworked/FeatureServer
- Layer: `Local Storm Reports` (`esriGeometryPoint`)
- Owner: `NWS.RHA_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
