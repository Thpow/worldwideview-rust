# Trends Web2015 — NC Counties2015

WorldWideView Rust data-source package for `arcgis.a98eea6bc144.l0`.

ArcGIS FeatureServer layer 'NCCounties2015' from 'TrendsWeb2015'. Maps of key health indicators for the current 5 year period including graphs of data showing the trends for the last 15 years.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a98eea6bc1444483ae00e0754b41c3dd
- Service: https://services.arcgis.com/iFBq2AW9XO0jYYF7/arcgis/rest/services/TrendsWeb2015/FeatureServer
- Layer: `NCCounties2015` (`esriGeometryPolygon`)
- Owner: `denright`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
