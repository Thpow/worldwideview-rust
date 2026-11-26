# Open Street Map Landuse Areas for Australia and Oceania — OSM AU Landuse

WorldWideView Rust data-source package for `arcgis.673845b78736.l0`.

ArcGIS FeatureServer layer 'OSM_AU_Landuse' from 'OpenStreetMap Landuse Areas for Australia and Oceania'. This feature layer provides access to OpenStreetMap landuse areas data for Australia and Oceania, which is updated frequently. Zoom in to medium scales (e.g. 1:80k) to see the features display. Click on layer for popup.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=673845b787364a059cdeaa733882505d
- Service: https://services-ap1.arcgis.com/iA7fZQOnjY9D67Zx/arcgis/rest/services/OSM_AU_Landuse/FeatureServer
- Layer: `OSM_AU_Landuse` (`esriGeometryPolygon`)
- Owner: `smoore3_osm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
