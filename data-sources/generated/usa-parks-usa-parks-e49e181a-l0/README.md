# USA Parks: USA Parks

WorldWideView Rust data-source package for `arcgis.e49e181ac82c.l0`.

ArcGIS FeatureServer layer 'USA Parks' from 'USA Parks'. USA Parks represents parks, gardens, and forests within the United States at national, state, county, regional, and city and local levels. Sourced by TomTom and updated annually.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e49e181ac82c46edac3ae601ebb3ef2d
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Detailed_Parks/FeatureServer
- Layer: `USA Parks` (`esriGeometryPolygon`)
- Owner: `esri_dm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
