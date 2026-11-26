# brand trade area example — brand trade areas

WorldWideView Rust data-source package for `arcgis.384f23bdaed3.l0`.

ArcGIS FeatureServer layer 'brand_trade_areas' from 'brand_trade_area_example'. Trade areas created at the median distance derived from human movement data of people visiting store locations, 9.06 miles.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=384f23bdaed34678a1f1372ea18d0e7a
- Service: https://services8.arcgis.com/r5nMFFrM0YYutfJu/arcgis/rest/services/brand_trade_area_example/FeatureServer
- Layer: `brand_trade_areas` (`esriGeometryPolygon`)
- Owner: `jmccune_geoai`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
