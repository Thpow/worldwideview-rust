# Points of Interest Thunder Bay — POI testexport

WorldWideView Rust data-source package for `arcgis.10c872aa81d5.l0`.

ArcGIS FeatureServer layer 'POI_testexport' from 'Points of Interest Thunder Bay'. A dataset that shows the locations of descriptive signage along the Great Lakes Maritime Heritage Trail in Northeast Michigan.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=10c872aa81d547cdae938d8e557c4fcf
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Points_of_Interest_Thunder_Bay/FeatureServer
- Layer: `POI_testexport` (`esriGeometryPoint`)
- Owner: `cassandra.sadler_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
