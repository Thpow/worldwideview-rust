# Route Airspace

WorldWideView Rust data-source package for `arcgis.8bf861bb9b41.l0`.

ArcGIS FeatureServer layer 'Route_Airspace' from 'Route_Airspace'. Route Airspace depicted on the United States, Puerto Rico, and Virgin Islands’ aeronautical charts

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8bf861bb9b414f4ea9f0ff2ca0f1a851
- Service: https://services6.arcgis.com/ssFJjBXIUyZDrSYZ/arcgis/rest/services/Route_Airspace/FeatureServer
- Layer: `Route_Airspace` (`esriGeometryPolygon`)
- Owner: `AeronauticalInformationServices_FAA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
