# Ozone

WorldWideView Rust data-source package for `arcgis.25fa1fc7dc80.l0`.

ArcGIS FeatureServer layer 'Ozone' from 'Ozone'. 2022 Summertime Airborne Ozone air quality data at the census tract level.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=25fa1fc7dc804c81b8372719712c9e56
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/nyc_sum_ozone_ct2020/FeatureServer
- Layer: `Ozone` (`esriGeometryPolygon`)
- Owner: `mocej.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
