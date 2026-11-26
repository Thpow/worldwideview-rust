# USA Railroads

WorldWideView Rust data-source package for `arcgis.088a858aa479.l0`.

ArcGIS FeatureServer layer 'USA Railroads' from 'USA Railroads'. USA Railroads presents a comprehensive database of the nation's railway system at 1:100,000 scale.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=088a858aa479444fae9d3bade2d457e5
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Railroads/FeatureServer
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
