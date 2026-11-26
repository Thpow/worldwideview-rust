# Puerto Rico Flood Zone

WorldWideView Rust data-source package for `arcgis.676165399c21.l0`.

ArcGIS FeatureServer layer 'Puerto_Rico_Flood_Zone' from 'Puerto Rico Flood Zone'. The Advisory Flood Zones are intended to serve as the best available data for understanding coastal and riverine flood hazard risk and the elevations that communities should build to in order to protect themselves from future flood events. The Advisory Coastal A Zone is intended to serve as the best available data for understanding coastal flood ha

- ArcGIS item: https://www.arcgis.com/home/item.html?id=676165399c21465d86bbc1c5fbad1c60
- Service: https://services6.arcgis.com/a523XM128lX5Nsff/arcgis/rest/services/Puerto_Rico_Flood_Zone/FeatureServer
- Layer: `Puerto_Rico_Flood_Zone` (`esriGeometryPolygon`)
- Owner: `centrors_HC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
