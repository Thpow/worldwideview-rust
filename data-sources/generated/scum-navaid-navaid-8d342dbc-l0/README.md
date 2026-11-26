# SCUM NavAid

WorldWideView Rust data-source package for `arcgis.8d342dbc80fc.l0`.

ArcGIS FeatureServer layer 'NavAid' from 'SCUM NavAid'. SCUM Navigation Aid

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8d342dbc80fc49ffb2528a4042952247
- Service: https://services7.arcgis.com/bF49JeI2xZRhCsD9/arcgis/rest/services/SCUM_NavAid/FeatureServer
- Layer: `NavAid` (`esriGeometryPolyline`)
- Owner: `JustinZero`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
