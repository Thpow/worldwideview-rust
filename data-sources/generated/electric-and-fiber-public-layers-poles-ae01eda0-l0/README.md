# Electric and Fiber (Public Layers) — Poles

WorldWideView Rust data-source package for `arcgis.ae01eda03c41.l0`.

ArcGIS FeatureServer layer 'Poles' from 'Electric and Fiber (Public Layers)'. Publicly accessible electric and fiber data in and around the City of Ocala, FL. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ae01eda03c41435499a26a913c831ed3
- Service: https://gis.ocalafl.org/arcgis/rest/services/Public/PowerFiber/FeatureServer
- Layer: `Poles` (`esriGeometryPoint`)
- Owner: `Ocala_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
