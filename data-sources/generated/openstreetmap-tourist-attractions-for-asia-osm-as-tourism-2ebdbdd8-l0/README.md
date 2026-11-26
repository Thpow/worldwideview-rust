# Open Street Map Tourist Attractions for Asia — OSM AS Tourism

WorldWideView Rust data-source package for `arcgis.2ebdbdd8bc90.l0`.

ArcGIS FeatureServer layer 'OSM_AS_Tourism' from 'OpenStreetMap Tourist Attractions for Asia'. This feature layer provides access to OpenStreetMap tourist attraction point data for Asia, which is updated frequently. Zoom in to large scales (e.g. 1:160k) to see the features display. Click on feature for popup.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2ebdbdd8bc9046a680c8a977949ff2e0
- Service: https://services-ap1.arcgis.com/iA7fZQOnjY9D67Zx/arcgis/rest/services/OSM_AS_Tourism/FeatureServer
- Layer: `OSM_AS_Tourism` (`esriGeometryPoint`)
- Owner: `smoore3_osm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
