# Elkhorn Fire08222020

WorldWideView Rust data-source package for `arcgis.7e13b78294f5.l0`.

ArcGIS FeatureServer layer 'ElkhornFire08222020' from 'ElkhornFire08222020'. Elkhorn Fire perimeter, burning in Tehama County, CA, as of 08/22/2020. Fire perimeter digitized using MODIS and VIIRS data and may not be 100% accurate.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7e13b78294f54750b7c24ca67910e7e5
- Service: https://services2.arcgis.com/3iNbxbY9zhyxPvde/arcgis/rest/services/ElkhornFire08222020/FeatureServer
- Layer: `ElkhornFire08222020` (`esriGeometryPolygon`)
- Owner: `jriskegomez`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
