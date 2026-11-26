# OPRD Rec Trails Hosted view — TR REC Trails

WorldWideView Rust data-source package for `arcgis.77766351435a.l0`.

ArcGIS FeatureServer layer 'TR_REC_TRAILS' from 'OPRD Rec Trails Hosted view'. This dataset contains geospatial polyline features representing officially maintained trails in Oregon State Parks. It was developed by the Oregon Parks and Recreation Department to support online trail maps and public navigation. The data includes paved and unpaved trails, trail names, average width, and length.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=77766351435a49e0b549da7512558d43
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/OPRD_Rec_Trails_Hosted_view/FeatureServer
- Layer: `TR_REC_TRAILS` (`esriGeometryPolyline`)
- Owner: `orstateparks`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
