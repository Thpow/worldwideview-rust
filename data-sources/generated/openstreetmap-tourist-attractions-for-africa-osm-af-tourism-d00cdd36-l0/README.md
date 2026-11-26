# Open Street Map Tourist Attractions for Africa — OSM AF Tourism

WorldWideView Rust data-source package for `arcgis.d00cdd36743a.l0`.

ArcGIS FeatureServer layer 'OSM_AF_Tourism' from 'OpenStreetMap Tourist Attractions for Africa'. This feature layer provides access to OpenStreetMap tourist attraction point data for Africa, which is updated frequently. Zoom in to large scales (e.g. 1:160k) to see the features display. Click on feature for popup.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d00cdd36743a4a2888d760f8dbd71ce5
- Service: https://services-eu1.arcgis.com/zci5bUiJ8olAal7N/arcgis/rest/services/OSM_AF_Tourism/FeatureServer
- Layer: `OSM_AF_Tourism` (`esriGeometryPoint`)
- Owner: `smoore2_osm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
