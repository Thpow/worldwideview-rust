# Master Data — Tunnel

WorldWideView Rust data-source package for `arcgis.28740eb8cf3d.l1`.

ArcGIS FeatureServer layer 'Tunnel' from 'Master Data'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=28740eb8cf3d4ac4a444399556f89c16
- Service: https://services3.arcgis.com/HLaa9jZADZMeGHY0/arcgis/rest/services/Test_Master/FeatureServer
- Layer: `Tunnel` (`esriGeometryPoint`)
- Owner: `SCCTD_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
