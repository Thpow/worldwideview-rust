# markets

WorldWideView Rust data-source package for `arcgis.0d92a632345a.l0`.

ArcGIS FeatureServer layer 'markets' from 'markets'. Analysis of farmers markets accessibility to public.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0d92a632345a46e5a6c5fd7a3420fbf4
- Service: https://services2.arcgis.com/j80Jz20at6Bi0thr/arcgis/rest/services/markets/FeatureServer
- Layer: `markets` (`esriGeometryPoint`)
- Owner: `esripress_ig_arcgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
