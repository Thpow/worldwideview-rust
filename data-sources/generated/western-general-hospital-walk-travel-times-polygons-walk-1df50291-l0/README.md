# Western General Hospital (Walk) — travel times polygons walk

WorldWideView Rust data-source package for `arcgis.1df502916800.l0`.

ArcGIS FeatureServer layer 'travel_times_polygons_walk' from 'Western General Hospital (Walk)'. 5, 15, and 30 minute walking time areas from the Western General Hospital included in The University of Edinburgh Campus Map: https://www.ed.ac.uk/maps/maps

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1df502916800425b98c21a313d52d927
- Service: https://services-eu1.arcgis.com/wdkaMMi37JKIwKkl/arcgis/rest/services/Western_General_Hospital_(Walk)/FeatureServer
- Layer: `travel_times_polygons_walk` (`esriGeometryPolygon`)
- Owner: `edinburgh.campusmap_edinageo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
