# Clean Energy — Points Of Interest (POI)

WorldWideView Rust data-source package for `arcgis.de9eb46a40ff.l1`.

ArcGIS FeatureServer layer 'Points Of Interest (POI)' from 'Clean Energy'. Clean Energy features for the University of California San Diego (UCSD)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=de9eb46a40ff43a7be7348545d5674dd
- Service: https://services9.arcgis.com/mXNwDpiENQiMIzRv/arcgis/rest/services/Clean_Energy/FeatureServer
- Layer: `Points Of Interest (POI)` (`esriGeometryPoint`)
- Owner: `AdminAGO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
