# Brevard County Coastal Lines — Brevard Erosion Control Lines

WorldWideView Rust data-source package for `arcgis.20a4ccd9467c.l0`.

ArcGIS FeatureServer layer 'Brevard_Erosion_Control_Lines' from 'Brevard County Coastal Lines'. Coastal line layers for Brevard County, Florida, including erosion control lines, a county coastal setback line, and Florida coastal construction control lines from 1981 and 1986.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=20a4ccd9467c4dd8a9200222dc4586d3
- Service: https://services2.arcgis.com/zfDSLldsAGQfwUz9/arcgis/rest/services/Brevard_Coastal_Lines/FeatureServer
- Layer: `Brevard_Erosion_Control_Lines` (`esriGeometryPolyline`)
- Owner: `james.shives.bcbocc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
