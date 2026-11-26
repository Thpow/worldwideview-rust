# Aviation Property Line

WorldWideView Rust data-source package for `arcgis.a5d328773037.l0`.

ArcGIS FeatureServer layer 'AviationPropertyLine' from 'Aviation Property Line'. Polygon feature class representing the airport boundary line between two pieces of property.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a5d3287730374fe68ceb749572ab7619
- Service: https://services.arcgis.com/8Pc9XBTAsYuxx9Ny/arcgis/rest/services/AviationPropertyLine_gdb/FeatureServer
- Layer: `AviationPropertyLine` (`esriGeometryPolygon`)
- Owner: `MDPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
