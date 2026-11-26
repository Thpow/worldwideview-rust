# River trinity map

WorldWideView Rust data-source package for `arcgis.c086b7667135.l0`.

ArcGIS FeatureServer layer 'MODIS Fire Radiative Power (9-24-20 - 10-21-20)' from 'River_trinity_map_WFL1'. River_trinity_map

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c086b76671354df39335f373c54cc2c5
- Service: https://services1.arcgis.com/QWTIBrIwJUnIdXND/arcgis/rest/services/River_trinity_map_WFL1/FeatureServer
- Layer: `MODIS Fire Radiative Power (9-24-20 - 10-21-20)` (`esriGeometryMultipoint`)
- Owner: `yurok_evdt@mit.edu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
