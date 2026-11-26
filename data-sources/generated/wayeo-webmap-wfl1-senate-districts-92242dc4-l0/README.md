# WAYEO_WebMap_WFL1: Senate Districts

WorldWideView Rust data-source package for `arcgis.92242dc49492.l0`.

ArcGIS FeatureServer layer 'Senate Districts' from 'WAYEO_WebMap_WFL1'. Updated web map for WAYEO, created March 2022. Updated layers include Congress, Indiana House, Indiana Senate, County Council, and County Commissioner. Updates Feb 2025: County Council, Townships, School Boards.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=92242dc49492424f8378103b52bfa480
- Service: https://services6.arcgis.com/3BIBAkkTYicFwv1e/arcgis/rest/services/WAYEO_WebMap_WFL1/FeatureServer
- Layer: `Senate Districts` (`esriGeometryPolygon`)
- Owner: `Prem_GIO_Broadband`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
