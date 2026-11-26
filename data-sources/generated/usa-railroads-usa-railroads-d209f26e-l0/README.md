# USA Railroads: USA Railroads

WorldWideView Rust data-source package for `arcgis.d209f26edc86.l0`.

ArcGIS FeatureServer layer 'USA Railroads' from 'USA Railroads'. The rail line dataset is a topological network that provides location and attributes information for use in network analysis applications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d209f26edc86485a9c631311e50d9940
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Railroads_1/FeatureServer
- Layer: `USA Railroads` (`esriGeometryPolyline`)
- Owner: `esri_dm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
