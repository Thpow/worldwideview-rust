# Class Airspace (matt viridon)

WorldWideView Rust data-source package for `arcgis.de7cee8a7a70.l0`.

ArcGIS FeatureServer layer 'Class_Airspace' from 'Class_Airspace'. Class Airspace depicted on the United States, Puerto Rico, and Virgin Islands’ aeronautical charts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=de7cee8a7a7042648bc68c887bcf9212
- Service: https://services6.arcgis.com/ssFJjBXIUyZDrSYZ/arcgis/rest/services/Class_Airspace/FeatureServer
- Layer: `Class_Airspace` (`esriGeometryPolygon`)
- Owner: `matt_viridon`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
