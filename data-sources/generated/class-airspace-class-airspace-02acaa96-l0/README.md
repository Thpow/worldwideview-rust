# Class Airspace

WorldWideView Rust data-source package for `arcgis.02acaa96762c.l0`.

ArcGIS FeatureServer layer 'Class_Airspace' from 'Class Airspace'. Class Airspace depicted on the United States, Puerto Rico, and Virgin Islands’ aeronautical charts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=02acaa96762c48b5a5db8a3e0eafee2b
- Service: https://services6.arcgis.com/ssFJjBXIUyZDrSYZ/arcgis/rest/services/Class_Airspace/FeatureServer
- Layer: `Class_Airspace` (`esriGeometryPolygon`)
- Owner: `jgrayson`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
