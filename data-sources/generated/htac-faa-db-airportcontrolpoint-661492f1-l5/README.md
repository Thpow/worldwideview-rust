# HTAC FAA DB — Airport Control Point

WorldWideView Rust data-source package for `arcgis.661492f134c9.l5`.

ArcGIS FeatureServer layer 'AirportControlPoint' from 'HTAC_FAA_DB'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=661492f134c940b5938fbe495851faff
- Service: https://services3.arcgis.com/KpTMgZmCVSozGfjL/arcgis/rest/services/HTAC_FAA_DB/FeatureServer
- Layer: `AirportControlPoint` (`esriGeometryPoint`)
- Owner: `mph_ryan_htac`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
