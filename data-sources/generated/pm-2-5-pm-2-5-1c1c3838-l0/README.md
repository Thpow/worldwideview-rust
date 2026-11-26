# PM 2.5

WorldWideView Rust data-source package for `arcgis.1c1c38383c00.l0`.

ArcGIS FeatureServer layer 'PM 2.5' from 'PM 2.5'. 2022 Annual Average fine particulate matter (less than 2.5 microns) air quality data at the census tract level.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1c1c38383c0044608d32b433b974ff9f
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/nyc_aa_pm_25_ct2020/FeatureServer
- Layer: `PM 2.5` (`esriGeometryPolygon`)
- Owner: `mocej.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
