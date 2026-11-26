# USA Major Cities: USA Major Cities

WorldWideView Rust data-source package for `arcgis.9df5e769bfe8.l0`.

ArcGIS FeatureServer layer 'USA Major Cities' from 'USA Major Cities'. This layer presents the locations of major cities within the United States with populations of approximately 10,000 or more, state capitals, and the national capital. It includes 2020 U.S. Census class, codes, and population information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9df5e769bfe8412b8de36a2e618c7672
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Major_Cities_/FeatureServer
- Layer: `USA Major Cities` (`esriGeometryPoint`)
- Owner: `esri_dm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
