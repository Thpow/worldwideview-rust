# Nitric Oxide

WorldWideView Rust data-source package for `arcgis.c88c4104120d.l0`.

ArcGIS FeatureServer layer 'Nitric Oxide' from 'Nitric Oxide'. 2022 Annual Average Airborne Nitric Oxide air quality data at the census tract level. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c88c4104120d41c9a8df9d8a63d53ec5
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/nyc_aa_nitric_oxide_ct2020/FeatureServer
- Layer: `Nitric Oxide` (`esriGeometryPolygon`)
- Owner: `mocej.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
