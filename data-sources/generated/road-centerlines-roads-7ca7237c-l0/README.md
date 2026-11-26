# Road Centerlines — Roads

WorldWideView Rust data-source package for `arcgis.7ca7237c1fd5.l0`.

ArcGIS FeatureServer layer 'Roads' from 'Road_Centerlines'. Road centerlines for Montclam County

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7ca7237c1fd54c4e8eba1391f096c743
- Service: https://services6.arcgis.com/GJ2uZAPsEvtmqpe1/arcgis/rest/services/Road_Centerlines_2016/FeatureServer
- Layer: `Roads` (`esriGeometryPolyline`)
- Owner: `mattwoolford`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
