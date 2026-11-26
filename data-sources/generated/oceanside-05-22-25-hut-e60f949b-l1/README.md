# Oceanside 05-22-25 — HUT

WorldWideView Rust data-source package for `arcgis.e60f949b6809.l1`.

ArcGIS FeatureServer layer 'HUT' from 'Oceanside 05-22-25'. Web map for Oceanside, CA.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e60f949b680941d4811efa99eb6d70a3
- Service: https://services-eu1.arcgis.com/aiYqGENiU4HdJYy1/arcgis/rest/services/OceansideTest_WFL1/FeatureServer
- Layer: `HUT` (`esriGeometryPoint`)
- Owner: `mdibbinsSNO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
