# Broadband Final — Unserved addresses

WorldWideView Rust data-source package for `arcgis.d4f9cc2e76ab.l60`.

ArcGIS FeatureServer layer 'Unserved_addresses' from 'Broadband_Final_WFL1'. The purpose of this project is to identify both served and unserved areas to the address level within Allegan County, Michigan.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d4f9cc2e76ab4a2ab827b515df6f1393
- Service: https://services7.arcgis.com/abcn8A25PPQFVHHF/arcgis/rest/services/Broadband_Final_WFL1/FeatureServer
- Layer: `Unserved_addresses` (`esriGeometryPoint`)
- Owner: `javalos_AlleganCo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
