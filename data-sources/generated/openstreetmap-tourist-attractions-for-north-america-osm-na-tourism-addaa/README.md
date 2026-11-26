# Open Street Map Tourist Attractions for North America — OSM NA Tourism

WorldWideView Rust data-source package for `arcgis.addaa517dde3.l0`.

ArcGIS FeatureServer layer 'OSM_NA_Tourism' from 'OpenStreetMap Tourist Attractions for North America'. This feature layer provides access to OpenStreetMap tourist attraction point data for North America, which is updated frequently. Zoom in to large scales (e.g. 1:160k) to see the features display. Click on feature for popup.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=addaa517dde346d1898c614fa91fd032
- Service: https://services6.arcgis.com/Do88DoK2xjTUCXd1/arcgis/rest/services/OSM_NA_Tourism/FeatureServer
- Layer: `OSM_NA_Tourism` (`esriGeometryPoint`)
- Owner: `smoore_osm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
