# In Development Franchises

WorldWideView Rust data-source package for `arcgis.a15022c6102a.l0`.

ArcGIS FeatureServer layer 'In Development Franchises' from 'In Development Franchises'. Paul Davis franchises currently going through Launch Protocol.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a15022c6102a4df3bbfdc47fe17dff42
- Service: https://services6.arcgis.com/qebPoj1e0VcxT68d/arcgis/rest/services/In_Development_Franchises/FeatureServer
- Layer: `In Development Franchises` (`esriGeometryPolygon`)
- Owner: `matt.griggs`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
