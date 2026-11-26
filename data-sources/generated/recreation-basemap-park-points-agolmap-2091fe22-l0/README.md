# Recreation Basemap — Park points AGOLmap

WorldWideView Rust data-source package for `arcgis.2091fe22a6b8.l0`.

ArcGIS FeatureServer layer 'Park_points_AGOLmap' from 'Recreation_Basemap'. Recreation basemap showing public recreation areas within Franklin.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2091fe22a6b84d73a7cfff9247cb9968
- Service: https://services.arcgis.com/RnGD2wABK1ZIJL6a/arcgis/rest/services/Recreation_Basemap/FeatureServer
- Layer: `Park_points_AGOLmap` (`esriGeometryPoint`)
- Owner: `ksjoberg`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
