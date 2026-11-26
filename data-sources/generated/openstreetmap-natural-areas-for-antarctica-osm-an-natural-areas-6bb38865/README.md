# Open Street Map Natural Areas for Antarctica — OSM AN Natural Areas

WorldWideView Rust data-source package for `arcgis.6bb3886574c0.l0`.

ArcGIS FeatureServer layer 'OSM_AN_Natural_Areas' from 'OpenStreetMap Natural Areas for Antarctica'. This feature layer provides access to OpenStreetMap natural area polygon data for Antarctica, which is updated frequently. Click on feature for popup.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6bb3886574c047278ac71a33be7bfc89
- Service: https://services-ap1.arcgis.com/iA7fZQOnjY9D67Zx/arcgis/rest/services/OSM_AN_Natural_Areas/FeatureServer
- Layer: `OSM_AN_Natural_Areas` (`esriGeometryPolygon`)
- Owner: `smoore3_osm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
