# Spans

WorldWideView Rust data-source package for `arcgis.f6fd6fc63633.l0`.

ArcGIS FeatureServer layer 'Spans' from 'Spans'. Transpower NZ Transmission Line Spans. This includes all overhead transmission lines. It is representational only of the centerline between each tower, pole or termination. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f6fd6fc63633482d9d246961ba650805
- Service: https://services3.arcgis.com/AkUq3zcWf7TVqyR9/arcgis/rest/services/Spans/FeatureServer
- Layer: `Spans` (`esriGeometryPolyline`)
- Owner: `Transpower_geospatial`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
