# NOAA Continuously Operating Reference Stations (CORS) Network — NOAA CORS Network (small)

WorldWideView Rust data-source package for `arcgis.99dc0ccc01f6.l0`.

ArcGIS FeatureServer layer 'NOAA CORS Network (small)' from 'NOAA Continuously Operating Reference Stations (CORS) Network'. The NOAA Continuously Operating Reference Stations (CORS) Network (NCN), managed by NOAA/National Geodetic Survey, provide Global Navigation Satellite System (GNSS) data, supporting three dimensional positioning, meteorology, space weather, and geophysical applications throughout the United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=99dc0ccc01f6449aa41a84fc57fe4171
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/NOAA_CORS_Network_Test/FeatureServer
- Layer: `NOAA CORS Network (small)` (`esriGeometryPoint`)
- Owner: `NGS.GIS_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
