# Nitrogen Dioxide

WorldWideView Rust data-source package for `arcgis.b36862708b12.l0`.

ArcGIS FeatureServer layer 'Nitrogen Dioxide' from 'Nitrogen Dioxide'. 2022 Annual Average Airborne Nitrogen Dioxide air quality data at the census tract level. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b36862708b124333977229a30bb72341
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/nyc_aa_nitrogen_dioxide_ct2020/FeatureServer
- Layer: `Nitrogen Dioxide` (`esriGeometryPolygon`)
- Owner: `mocej.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
