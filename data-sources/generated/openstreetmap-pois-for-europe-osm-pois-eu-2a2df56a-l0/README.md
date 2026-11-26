# Open Street Map POIs for Europe — OSM Pois EU

WorldWideView Rust data-source package for `arcgis.2a2df56a7c86.l0`.

ArcGIS FeatureServer layer 'OSM_POIs_EU' from 'OpenStreetMap POIs for Europe'. This feature layer provides access to OpenStreetMap point of interest (POI) data, which is updated frequently. Zoom in to large scales (e.g. 1:160k) to see the POI features display. Click on layer for popup.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2a2df56a7c8643d38689be6534b41e0c
- Service: https://services-eu1.arcgis.com/zci5bUiJ8olAal7N/arcgis/rest/services/OpenStreetMap_POIs_for_Europe/FeatureServer
- Layer: `OSM_POIs_EU` (`esriGeometryPoint`)
- Owner: `smoore2_osm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
