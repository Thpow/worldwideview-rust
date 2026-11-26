# Hurricane Evacuation Centers

WorldWideView Rust data-source package for `arcgis.a188cddae505.l0`.

ArcGIS FeatureServer layer 'Evacuation_Centers' from 'Hurricane Evacuation Centers'. This layer contains Evacuation Centers and is used in the Hurricane Evacuation Zone Finder app

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a188cddae5054a61804b0fa405bc6044
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/Hurricane_Evacuation_Centers_PROD_view/FeatureServer
- Layer: `Evacuation_Centers` (`esriGeometryPoint`)
- Owner: `maps.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
