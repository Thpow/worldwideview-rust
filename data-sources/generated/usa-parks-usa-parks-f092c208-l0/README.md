# USA Parks: USA_Parks

WorldWideView Rust data-source package for `arcgis.f092c20803a0.l0`.

ArcGIS FeatureServer layer 'USA_Parks' from 'USA Parks'. This layer presents National and State parks and forests, along with County, Regional and Local parks within the United States. Sourced from TomTom and updated annually. (Retiring)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f092c20803a047cba81fbf1e30eff0b5
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Parks/FeatureServer
- Layer: `USA_Parks` (`esriGeometryPolygon`)
- Owner: `esri_dm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
