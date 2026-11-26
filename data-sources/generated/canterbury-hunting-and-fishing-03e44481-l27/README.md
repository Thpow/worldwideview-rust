# Canterbury — Hunting and Fishing

WorldWideView Rust data-source package for `arcgis.03e444819249.l27`.

ArcGIS FeatureServer layer 'Hunting and Fishing' from 'Canterbury'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=03e4448192494e5a82f071fc7e5e15d1
- Service: https://services2.arcgis.com/b5ADKIcWivL5vNaV/arcgis/rest/services/Canterbury/FeatureServer
- Layer: `Hunting and Fishing` (`esriGeometryPoint`)
- Owner: `NZWAC_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
