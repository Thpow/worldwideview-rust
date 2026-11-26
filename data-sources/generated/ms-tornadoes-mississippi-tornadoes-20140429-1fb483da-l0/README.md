# MS Tornadoes

WorldWideView Rust data-source package for `arcgis.1fb483daf264.l0`.

ArcGIS FeatureServer layer 'Mississippi_Tornadoes_20140429' from 'MS_Tornadoes'. Tornado tracks and approximate swaths from April 28th, 2014 outbreak.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1fb483daf26448c884b3fec05af69177
- Service: https://services.arcgis.com/DO4gTjwJVIJ7O9Ca/arcgis/rest/services/MS_Tornadoes/FeatureServer
- Layer: `Mississippi_Tornadoes_20140429` (`esriGeometryPolygon`)
- Owner: `EsriDRP_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
