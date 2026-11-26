# Emergency Facilities — Police Stations

WorldWideView Rust data-source package for `arcgis.c799b7299849.l0`.

ArcGIS FeatureServer layer 'Police Stations' from 'Emergency_Facilities'. Massachusetts Police Stations, Fire Stations, Hospitals

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c799b729984949e4b426507434bd75ac
- Service: https://services1.arcgis.com/TXaY625xGc0yvAuQ/arcgis/rest/services/Emergency_Facilities/FeatureServer
- Layer: `Police Stations` (`esriGeometryPoint`)
- Owner: `dlkocis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
