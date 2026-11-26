# officialplan — AMIS

WorldWideView Rust data-source package for `arcgis.a3926db1a2c7.l2`.

ArcGIS FeatureServer layer 'AMIS' from 'officialplan'. Official Plan layers

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a3926db1a2c74911b93e35415c28e5c3
- Service: https://services5.arcgis.com/hBzKXYlsDR65jdAs/arcgis/rest/services/officialplan/FeatureServer
- Layer: `AMIS` (`esriGeometryPoint`)
- Owner: `jburke_espanola`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
