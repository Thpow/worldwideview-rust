# Panama Canal Shipping

WorldWideView Rust data-source package for `arcgis.511138f5f44a.l0`.

ArcGIS FeatureServer layer 'Shipping' from 'PanamaCanalShipping'. Panama Canal shipping

- ArcGIS item: https://www.arcgis.com/home/item.html?id=511138f5f44a4fb191f3316af2c7617b
- Service: https://services.arcgis.com/hRUr1F8lE8Jq2uJo/arcgis/rest/services/PanamaCanalShipping/FeatureServer
- Layer: `Shipping` (`esriGeometryPoint`)
- Owner: `kgorton`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
