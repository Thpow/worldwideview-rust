# ATS Route (jgrayson)

WorldWideView Rust data-source package for `arcgis.ad8bd1984ef9.l0`.

ArcGIS FeatureServer layer 'ATS_Route' from 'ATS Route'. ATS Routes of the United States, Puerto Rico, and Virgin Islands.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ad8bd1984ef943e4b477490ea71d904e
- Service: https://services6.arcgis.com/ssFJjBXIUyZDrSYZ/arcgis/rest/services/ATS_Route/FeatureServer
- Layer: `ATS_Route` (`esriGeometryPolyline`)
- Owner: `jgrayson`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
