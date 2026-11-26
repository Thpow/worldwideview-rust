# Pending Route Airspace

WorldWideView Rust data-source package for `arcgis.cd0568f040ed.l0`.

ArcGIS FeatureServer layer 'Pending_Route_Airspace' from 'Pending_Route_Airspace'. Route Airspace depicted on the United States, Puerto Rico, and Virgin Islands’ aeronautical charts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cd0568f040ed4cfc8e2c84afc10d24fd
- Service: https://services6.arcgis.com/ssFJjBXIUyZDrSYZ/arcgis/rest/services/Pending_Route_Airspace/FeatureServer
- Layer: `Pending_Route_Airspace` (`esriGeometryPolygon`)
- Owner: `AeronauticalInformationServices_FAA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
