# Beta NOAA Continuously Operating Reference Stations (CORS) Network view — NOAA CORS Network

WorldWideView Rust data-source package for `arcgis.b07d76c5d53e.l2`.

ArcGIS FeatureServer layer 'NOAA CORS Network (Active)' from 'Beta NOAA Continuously Operating Reference Stations (CORS) Network view'. The NOAA Continuously Operating Reference Stations (CORS) Network (NCN), managed by NOAA/National Geodetic Survey, provide Global Navigation Satellite System (GNSS) data, supporting three dimensional positioning, meteorology, space weather, and geophysical applications throughout the United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b07d76c5d53e459fa25b17456e73b585
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/NOAA_CORS_Network_view/FeatureServer
- Layer: `NOAA CORS Network (Active)` (`esriGeometryPoint`)
- Owner: `NGS.GIS_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
