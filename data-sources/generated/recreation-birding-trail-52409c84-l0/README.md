# Recreation — Birding Trail

WorldWideView Rust data-source package for `arcgis.52409c8425f4.l0`.

ArcGIS FeatureServer layer 'Birding Trail' from 'Recreation'. A layer showing trails and points of interest in Washington and Hancock Counties along the Bold Coast Scenic Byway and beyond.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=52409c8425f44195983a502bef692a3e
- Service: https://services1.arcgis.com/Hi6kEmQzn9cl2oYk/arcgis/rest/services/Recreation/FeatureServer
- Layer: `Birding Trail` (`esriGeometryPoint`)
- Owner: `ummgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
