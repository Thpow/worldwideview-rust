# Ice Routes

WorldWideView Rust data-source package for `arcgis.e9dd1561e22e.l0`.

ArcGIS FeatureServer layer 'Ice Routes' from 'Ice Routes'. A single line representation of the snow and ice clearance routes provided by HRM Transportation and Public Works. The route also indicate what material is used for street treatment such as salt or sand, and priority.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e9dd1561e22e4a149c5b45f54ec0942d
- Service: https://services2.arcgis.com/11XBiaBYA9Ep0yNJ/arcgis/rest/services/Ice_Routes/FeatureServer
- Layer: `Ice Routes` (`esriGeometryPolyline`)
- Owner: `opendata_HRM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
