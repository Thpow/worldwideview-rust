# PWD SWUF — Impervious Cover

WorldWideView Rust data-source package for `arcgis.00570605c1d4.l0`.

ArcGIS FeatureServer layer 'Impervious Cover' from 'PWD SWUF'. Map product layers used in the Public Works Storm Water Utility Fee application.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=00570605c1d44a3e96b1b41a31402074
- Service: https://services.arcgis.com/g1fRTDLeMgspWrYp/arcgis/rest/services/PWD_SWUF/FeatureServer
- Layer: `Impervious Cover` (`esriGeometryPolygon`)
- Owner: `CoSAGIS_Opendata`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
