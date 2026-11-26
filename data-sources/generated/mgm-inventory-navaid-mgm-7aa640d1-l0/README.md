# MGM Inventory — Navaid MGM

WorldWideView Rust data-source package for `arcgis.7aa640d13ba4.l0`.

ArcGIS FeatureServer layer 'NAVAID_MGM' from 'MGM_Inventory'. Inventory of Terminal Area at Montgomery Airport

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7aa640d13ba44173af49918ef2021262
- Service: https://services3.arcgis.com/7ScJ8q0HhcQyXcHe/arcgis/rest/services/MGM_Inventory/FeatureServer
- Layer: `NAVAID_MGM` (`esriGeometryPoint`)
- Owner: `envsouth`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
