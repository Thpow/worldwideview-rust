# Panama Districts Boundaries - 2016 — Districts

WorldWideView Rust data-source package for `arcgis.8f1c5499d3a8.l0`.

ArcGIS FeatureServer layer 'Districts' from 'Panama Districts Boundaries - 2016'. This layer features the administrative division of the districts of the Republic of Panama. Digitization was made from the 1:25,000 topographic maps of the National Geographic Institute "Tommy Guardia" and several satellite images.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8f1c5499d3a8423888454cfee5b45586
- Service: https://services2.arcgis.com/HRY6x8qt5qjGnAA9/arcgis/rest/services/Panama_Distric_Boundaries/FeatureServer
- Layer: `Districts` (`esriGeometryPolygon`)
- Owner: `stridataportal`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
