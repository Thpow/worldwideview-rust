# Bike Infrastructure and Suggested Routes

WorldWideView Rust data-source package for `arcgis.460bba098350.l0`.

ArcGIS FeatureServer layer 'Bike Infrastructure and Suggested Routes' from 'Bike Infrastructure and Suggested Routes'. Line representation of existing and suggested bike routes and infrastructure within the Halifax Regional Municipality.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=460bba0983504ff9a3d74f144128b1ad
- Service: https://services2.arcgis.com/11XBiaBYA9Ep0yNJ/arcgis/rest/services/Bike_Infrastructure_and_Suggested_Routes/FeatureServer
- Layer: `Bike Infrastructure and Suggested Routes` (`esriGeometryPolyline`)
- Owner: `opendata_HRM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
