# perim May22

WorldWideView Rust data-source package for `arcgis.0c18e83b88d2.l0`.

ArcGIS FeatureServer layer 'perim_May22' from 'perim_May22'. Static snapshot of data from Esri's USA Current Wildfires feature service in ArcGIS Online's Living Atlas. This layer shows wildfires that have been updated within the past 7 days in the United States from IRWIN and NIFC information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0c18e83b88d24749971aaaf7dd5ca2b4
- Service: https://services4.arcgis.com/z5QlFXK0gOIvsPsP/arcgis/rest/services/perim_May22/FeatureServer
- Layer: `perim_May22` (`esriGeometryPolygon`)
- Owner: `cwelsh@isd94.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
