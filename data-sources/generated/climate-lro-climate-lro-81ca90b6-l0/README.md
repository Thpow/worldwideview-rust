# Climate LRO

WorldWideView Rust data-source package for `arcgis.81ca90b660a7.l0`.

ArcGIS FeatureServer layer 'Climate_LRO' from 'Climate_LRO'. Climate sites monitored by the Logan River Observatory.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=81ca90b660a7431ab6ecc0e010f62f98
- Service: https://services1.arcgis.com/WTeo28TIuKuIFAJu/arcgis/rest/services/Climate_LRO/FeatureServer
- Layer: `Climate_LRO` (`esriGeometryPoint`)
- Owner: `abby.bushman`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
