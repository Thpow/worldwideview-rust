# California — Airports

WorldWideView Rust data-source package for `arcgis.025063719c32.l0`.

ArcGIS FeatureServer layer 'Airports' from 'California_gdb'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=025063719c32408dbd4fb608faa28d2a
- Service: https://services8.arcgis.com/ML80yG6TgrvivqSp/arcgis/rest/services/California_gdb/FeatureServer
- Layer: `Airports` (`esriGeometryPoint`)
- Owner: `jimmy_tr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
