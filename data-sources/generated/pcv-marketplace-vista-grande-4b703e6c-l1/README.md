# PCV Marketplace — Vista Grande

WorldWideView Rust data-source package for `arcgis.4b703e6ca059.l1`.

ArcGIS FeatureServer layer 'Vista_Grande' from 'PCV Marketplace'. Vista Grande Dining facility at Cal Poly

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4b703e6ca0594635a41f07a22b9c0695
- Service: https://services6.arcgis.com/2p89s65aBU4qN9v4/arcgis/rest/services/Vista_Grande/FeatureServer
- Layer: `Vista_Grande` (`esriGeometryPoint`)
- Owner: `dfrobins`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
