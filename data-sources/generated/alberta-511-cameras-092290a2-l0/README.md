# Alberta 511 — Cameras

WorldWideView Rust data-source package for `arcgis.092290a24e14.l0`.

ArcGIS FeatureServer layer 'Cameras' from 'Alberta 511'. Live road event information from Alberta 511, updated every 15 minutes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=092290a24e14457fad68ca404f00b477
- Service: https://services.arcgis.com/wjcPoefzjpzCgffS/arcgis/rest/services/Alberta511/FeatureServer
- Layer: `Cameras` (`esriGeometryPoint`)
- Owner: `EsriCanadaContent`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
