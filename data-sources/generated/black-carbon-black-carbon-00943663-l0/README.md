# Black Carbon

WorldWideView Rust data-source package for `arcgis.009436636883.l0`.

ArcGIS FeatureServer layer 'Black Carbon' from 'Black Carbon'. 2022 Black Carbon air quality data at the census tract level. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0094366368834ac48c7056035a9ce704
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/nyc_aa_black_carbon_ct2020/FeatureServer
- Layer: `Black Carbon` (`esriGeometryPolygon`)
- Owner: `mocej.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
