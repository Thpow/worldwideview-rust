# Open Street Map Buildings for Australia and Oceania — OSM AU Buildings

WorldWideView Rust data-source package for `arcgis.651512cac36c.l0`.

ArcGIS FeatureServer layer 'OSM_AU_Buildings' from 'OpenStreetMap Buildings for Australia and Oceania'. This feature layer provides access to OpenStreetMap buildings data for Australia and Oceania, which is updated frequently. Zoom in to large scales (e.g. 1:10k) to see the building features display. Click on feature for popup.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=651512cac36c48ba95c88c380ff8fac5
- Service: https://services-ap1.arcgis.com/iA7fZQOnjY9D67Zx/arcgis/rest/services/OSM_AU_Buildings/FeatureServer
- Layer: `OSM_AU_Buildings` (`esriGeometryPolygon`)
- Owner: `smoore3_osm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
