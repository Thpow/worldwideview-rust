# Street Name Routes: Street Name Routes

WorldWideView Rust data-source package for `arcgis.6d93ecf9e2a3.l0`.

ArcGIS FeatureServer layer 'Street Name Routes' from 'Street Name Routes'. Single line representation of street name routes within the Halifax Regional Municipality, derived from the Street Centrelines dataset and segmented by community boundaries and full street names.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6d93ecf9e2a348b891e1d5f21c436fe1
- Service: https://services2.arcgis.com/11XBiaBYA9Ep0yNJ/arcgis/rest/services/Street_Name_Routes/FeatureServer
- Layer: `Street Name Routes` (`esriGeometryPolyline`)
- Owner: `opendata_HRM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
