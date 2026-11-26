# Ontario 511 — EventPoints

WorldWideView Rust data-source package for `arcgis.6982052d57d9.l0`.

ArcGIS FeatureServer layer 'EventPoints' from 'Ontario 511'. Live road event information Ontario 511, updated every 15 minutes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6982052d57d944cc9efa0378841fd10a
- Service: https://services.arcgis.com/wjcPoefzjpzCgffS/arcgis/rest/services/Ontario_511/FeatureServer
- Layer: `EventPoints` (`esriGeometryPoint`)
- Owner: `EsriCanadaContent`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
