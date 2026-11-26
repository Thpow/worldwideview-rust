# Grocery Stores — Grocery Stores 2021

WorldWideView Rust data-source package for `arcgis.db8e882d28d9.l1`.

ArcGIS FeatureServer layer 'Grocery_Stores_2021' from 'Grocery Stores'. Grocery stores in Boston, as of June 2021. Source: BPDA Research Business Listing Database, June 28 2021.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=db8e882d28d949aca591b910bced52b8
- Service: https://services.arcgis.com/sFnw0xNflSi8J0uh/arcgis/rest/services/Grocery_Stores/FeatureServer
- Layer: `Grocery_Stores_2021` (`esriGeometryPoint`)
- Owner: `153797_boston`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
