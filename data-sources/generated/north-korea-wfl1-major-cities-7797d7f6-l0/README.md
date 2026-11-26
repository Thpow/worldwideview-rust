# North Korea — Major Cities

WorldWideView Rust data-source package for `arcgis.7797d7f6ce40.l0`.

ArcGIS FeatureServer layer 'Major Cities' from 'North Korea_WFL1'. EGP regional map showing North Korea and target cities within their current missile range.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7797d7f6ce404d12804e026b78a5bb3b
- Service: https://services4.arcgis.com/Fhkt83CfYokOr9NT/arcgis/rest/services/North_Korea_WFL1/FeatureServer
- Layer: `Major Cities` (`esriGeometryPoint`)
- Owner: `Misajet`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
