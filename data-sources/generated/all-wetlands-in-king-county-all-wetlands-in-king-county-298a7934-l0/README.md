# All Wetlands in King County: All Wetlands in King County

WorldWideView Rust data-source package for `arcgis.298a79346b6f.l0`.

ArcGIS FeatureServer layer 'All Wetlands in King County' from 'All Wetlands in King County'. Consolidate external King County wetland data from other local agencies into one feature class for updating the King County wetland layer.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=298a79346b6f46219aff4eaf0ae1dd96
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/WETLAND_ALL_AREA_1465/FeatureServer
- Layer: `All Wetlands in King County` (`esriGeometryPolygon`)
- Owner: `KingCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
