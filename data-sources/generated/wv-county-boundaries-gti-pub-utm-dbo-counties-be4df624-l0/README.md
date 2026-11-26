# WV County Boundaries: GTI_PUB_UTM.DBO.Counties

WorldWideView Rust data-source package for `arcgis.be4df6243bf6.l0`.

ArcGIS FeatureServer layer 'GTI_PUB_UTM.DBO.Counties' from 'WV County Boundaries'. Data Current as of 2026; Published July 2026 Data set displays County Boundaries Scale: 1:24000 Extent: Statewide Attribute Information: Federal Information Processing Standards (FIPS) codes and 2000 Census data. Data source: U.S. Geological Survey & WV Department of Environmental Protection Data created: 2002 Coordinate System: Latitude/longitude 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=be4df6243bf648e39fa8f241482324c4
- Service: https://services2.arcgis.com/xLpB90lOmCXYDAWo/arcgis/rest/services/WV_Counties/FeatureServer
- Layer: `GTI_PUB_UTM.DBO.Counties` (`esriGeometryPolygon`)
- Owner: `WVDOT_Publisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
