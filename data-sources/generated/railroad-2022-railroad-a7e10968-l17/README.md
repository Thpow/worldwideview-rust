# Railroad 2022 — Railroad

WorldWideView Rust data-source package for `arcgis.a7e109680660.l17`.

ArcGIS FeatureServer layer 'RAILROAD' from 'Railroad 2022'. Please see the following link for additional documentation and contact information. https://github.com/CityOfNewYork/nyc-planimetrics/blob/planimetrics-2022/Capture_Rules.md 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a7e1096806604d4290b8b14c389ca89a
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/Railroad_2022/FeatureServer
- Layer: `RAILROAD` (`esriGeometryPolyline`)
- Owner: `maps.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
