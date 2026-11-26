# BC major basins — BC Basins GoogleMapPL

WorldWideView Rust data-source package for `arcgis.7fe30c4a1cc3.l0`.

ArcGIS FeatureServer layer 'BC_Basins_GoogleMapPL' from 'BC major basins'. Watershed boundaries for major river basins in British Columbia. Used for map products produced by the River Forecast Centre.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7fe30c4a1cc34d14b560d868429bda35
- Service: https://services6.arcgis.com/ubm4tcTYICKBpist/arcgis/rest/services/BC_Basins_GoogleMapPL/FeatureServer
- Layer: `BC_Basins_GoogleMapPL` (`esriGeometryPolyline`)
- Owner: `EM.RFC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
