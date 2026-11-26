# Lockyer 7 — Dam or weir

WorldWideView Rust data-source package for `arcgis.be0288747a37.l2`.

ArcGIS FeatureServer layer 'Dam or weir' from 'Lockyer_v1_7'. This is a feature layer hosted map service for the Lockyer Creek Map Journal

- ArcGIS item: https://www.arcgis.com/home/item.html?id=be0288747a3749f39a392df78faa61f6
- Service: https://services1.arcgis.com/HrMiNYsSqqPpLTDE/arcgis/rest/services/Lockyer_v1_7/FeatureServer
- Layer: `Dam or weir` (`esriGeometryPoint`)
- Owner: `wetlands_qgsp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
