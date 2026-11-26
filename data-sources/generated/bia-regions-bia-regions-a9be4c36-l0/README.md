# BIA Regions: BIA Regions

WorldWideView Rust data-source package for `arcgis.a9be4c360a15.l0`.

ArcGIS FeatureServer layer 'BIA Regions' from 'BIA Regions'. This dataset displays the twelve Bureau of Indian Affairs Regions: Alaska, Eastern, Eastern Oklahoma, Great Plains, Midwest, Navajo, Northwest, Pacific, Rocky Mountain, Southern Plains, Southwest, Western.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a9be4c360a154a8faf2f75de0880847f
- Service: https://biamaps.geoplatform.gov/server/rest/services/BOGS/BIA_Regions/FeatureServer
- Layer: `BIA Regions` (`esriGeometryPolygon`)
- Owner: `sara.hedrick@indianaffairs.gov_BIA_Geospatial`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
