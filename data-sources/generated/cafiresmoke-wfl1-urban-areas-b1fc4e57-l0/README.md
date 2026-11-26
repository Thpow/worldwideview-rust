# CAFireSmoke — Urban Areas

WorldWideView Rust data-source package for `arcgis.b1fc4e573dbb.l0`.

ArcGIS FeatureServer layer 'Urban Areas' from 'CAFireSmoke_WFL1'. A map of current wildfires and smoke forecasts in California.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b1fc4e573dbb41bbbbb4e1dbaf121ef8
- Service: https://services2.arcgis.com/EJBJ6iaHlb2c1Uh1/arcgis/rest/services/CAFireSmoke_WFL1/FeatureServer
- Layer: `Urban Areas` (`esriGeometryPolygon`)
- Owner: `ewong25`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
