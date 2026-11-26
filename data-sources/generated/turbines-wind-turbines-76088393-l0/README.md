# Wind Turbines

WorldWideView Rust data-source package for `arcgis.76088393e2e0.l0`.

ArcGIS FeatureServer layer 'Wind Turbines' from 'Turbines'. Turbines for the proposed Swift Wind Farm.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=76088393e2e0416a80904faf0ee56575
- Service: https://services2.arcgis.com/j80Jz20at6Bi0thr/arcgis/rest/services/Turbines/FeatureServer
- Layer: `Wind Turbines` (`esriGeometryPoint`)
- Owner: `Learn_ArcGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
