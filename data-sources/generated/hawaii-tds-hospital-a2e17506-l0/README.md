# Hawaii TDS — Hospital

WorldWideView Rust data-source package for `arcgis.a2e175060a1e.l0`.

ArcGIS FeatureServer layer 'Hospital' from 'Hawaii_TDS'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a2e175060a1e43adb072ba3f1c6f09cc
- Service: https://services6.arcgis.com/45Bi71ELwgPzJMb8/arcgis/rest/services/Hawaii_TDS/FeatureServer
- Layer: `Hospital` (`esriGeometryPoint`)
- Owner: `tgd`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
