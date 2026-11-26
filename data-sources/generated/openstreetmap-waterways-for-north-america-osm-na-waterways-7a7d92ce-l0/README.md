# Open Street Map Waterways for North America — OSM NA Waterways

WorldWideView Rust data-source package for `arcgis.7a7d92cef2c4.l0`.

ArcGIS FeatureServer layer 'OSM_NA_Waterways' from 'OpenStreetMap Waterways for North America'. This feature layer provides access to OpenStreetMap waterways data for North America, which is updated frequently. Zoom in to medium scales (e.g. 1:160k) to see the waterway features display. Click on layer for popup.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7a7d92cef2c442c1a352d902e1f2f577
- Service: https://services6.arcgis.com/Do88DoK2xjTUCXd1/arcgis/rest/services/OSM_NA_Waterways/FeatureServer
- Layer: `OSM_NA_Waterways` (`esriGeometryPolyline`)
- Owner: `smoore_osm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
