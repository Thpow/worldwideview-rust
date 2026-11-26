# Honduras data

WorldWideView Rust data-source package for `arcgis.6e93d9654e75.l0`.

ArcGIS FeatureServer layer 'Honduras_data' from 'Honduras_data'. Honduras data covering violence and protests.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6e93d9654e754824bbd571aaf5d810b2
- Service: https://services3.arcgis.com/B6CHJt1OHqqjBisS/arcgis/rest/services/Honduras_data/FeatureServer
- Layer: `Honduras_data` (`esriGeometryPoint`)
- Owner: `lflanagan_washlee`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
