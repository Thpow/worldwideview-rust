# Historic Flooding

WorldWideView Rust data-source package for `arcgis.094308c84120.l1`.

ArcGIS FeatureServer layer 'Historic Flooding' from 'Historic Flooding'. A layer showing the recorded extents of flood events. This layer was prepared to support the preparation of the Level 1 Strategic Flood Risk Assessment (SFRA) (2019)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=094308c84120424b9db8af4ebd46b418
- Service: https://services6.arcgis.com/Qptn479QktK11k72/arcgis/rest/services/Historic_Flooding/FeatureServer
- Layer: `Historic Flooding` (`esriGeometryPolygon`)
- Owner: `owen.robinson_eastriding`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
