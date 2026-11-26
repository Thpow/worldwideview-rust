# NATS Layout — Toilets

WorldWideView Rust data-source package for `arcgis.f23a23912dbd.l1`.

ArcGIS FeatureServer layer 'Toilets' from 'NATS Layout'. This map shows a layout of NATS.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f23a23912dbd4fadbca50845512be3a4
- Service: https://services.arcgis.com/lkHhAsiwtcKnwSeA/arcgis/rest/services/NATS_Layout_WFL1/FeatureServer
- Layer: `Toilets` (`esriGeometryPoint`)
- Owner: `ArcGIS_DemoBz`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
