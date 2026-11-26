# Open Street Map Railways for North America — OSM NA Railways

WorldWideView Rust data-source package for `arcgis.e1357b0817ca.l0`.

ArcGIS FeatureServer layer 'OSM_NA_Railways' from 'OpenStreetMap Railways for North America'. This feature layer provides access to OpenStreetMap railways data for North America, which is updated frequently. Zoom in to medium scales (e.g. 1:160k) to see the railway features display. Click on layer for popup.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e1357b0817ca4a2ca41f546f8a114b66
- Service: https://services6.arcgis.com/Do88DoK2xjTUCXd1/arcgis/rest/services/OSM_Railways_NA/FeatureServer
- Layer: `OSM_NA_Railways` (`esriGeometryPolyline`)
- Owner: `smoore_osm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
