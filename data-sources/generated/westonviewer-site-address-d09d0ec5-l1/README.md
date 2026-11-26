# Weston Viewer — Site Address

WorldWideView Rust data-source package for `arcgis.d09d0ec5b5ad.l1`.

ArcGIS FeatureServer layer 'Site Address' from 'WestonViewer'. Weston County Viewer layers.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d09d0ec5b5ad46f0bec220a105b8ced8
- Service: https://services2.arcgis.com/3vf4sgqBAWcEpmNB/arcgis/rest/services/WestonViewer/FeatureServer
- Layer: `Site Address` (`esriGeometryPoint`)
- Owner: `maxmasters_crook`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
