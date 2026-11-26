# Open Street Map Tourist Attractions for Europe — OSM Tourism EU

WorldWideView Rust data-source package for `arcgis.00281e52fa0a.l0`.

ArcGIS FeatureServer layer 'OSM_Tourism_EU' from 'OpenStreetMap Tourist Attractions for Europe'. This feature layer provides access to OpenStreetMap tourist attraction point data for Europe, which is updated frequently. Zoom in to large scales (e.g. 1:160k) to see the features display. Click on feature for popup.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=00281e52fa0a4d8ea5f58c3a6a779a97
- Service: https://services-eu1.arcgis.com/zci5bUiJ8olAal7N/arcgis/rest/services/OSM_EU_Tourism/FeatureServer
- Layer: `OSM_Tourism_EU` (`esriGeometryPoint`)
- Owner: `smoore2_osm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
