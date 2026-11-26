# Watersheds in Canada — Sub Drainage Area

WorldWideView Rust data-source package for `arcgis.12b6e33d5a75.l0`.

ArcGIS FeatureServer layer 'Sub Drainage Area' from 'Watersheds in Canada'. This feature layer depicts the watershed boundaries of Canada.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=12b6e33d5a754c92b97ae5d0fed6940a
- Service: https://services.arcgis.com/As5CFN3ThbQpy8Ph/arcgis/rest/services/1Watersheds/FeatureServer
- Layer: `Sub Drainage Area` (`esriGeometryPolygon`)
- Owner: `EsriCanadaEducation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
