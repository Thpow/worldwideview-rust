# shooting range

WorldWideView Rust data-source package for `arcgis.005ef84f5a0a.l38`.

ArcGIS FeatureServer layer 'shooting_range' from 'shooting_range'. Finnish Defense Forces shooting ranges

- ArcGIS item: https://www.arcgis.com/home/item.html?id=005ef84f5a0a48bf8d6c3a3979dcf151
- Service: https://services-eu1.arcgis.com/3AQN8IjY2sVAX7EP/arcgis/rest/services/shooting_range/FeatureServer
- Layer: `shooting_range` (`esriGeometryPolygon`)
- Owner: `matti.sarja_PV`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
