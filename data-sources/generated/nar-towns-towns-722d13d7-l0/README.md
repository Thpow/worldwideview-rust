# NAR Towns

WorldWideView Rust data-source package for `arcgis.722d13d7a8b0.l0`.

ArcGIS FeatureServer layer 'Towns' from 'NAR_Towns'. Cities and towns in the Northern Agricultural Region and surrounds

- ArcGIS item: https://www.arcgis.com/home/item.html?id=722d13d7a8b04f26997762ef55a60a25
- Service: https://services1.arcgis.com/mUAz725hB6g8FqK5/arcgis/rest/services/NAR_Towns/FeatureServer
- Layer: `Towns` (`esriGeometryPoint`)
- Owner: `NACC_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
