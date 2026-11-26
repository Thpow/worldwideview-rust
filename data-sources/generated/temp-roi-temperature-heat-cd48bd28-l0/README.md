# Temp ROI — Temperature (Heat)

WorldWideView Rust data-source package for `arcgis.cd48bd28d91d.l0`.

ArcGIS FeatureServer layer 'Temperature (Heat)' from 'Temp_ROI'. Temperature 1km grids classified by ROI (percentile med)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cd48bd28d91d4a5383150ed20eca325a
- Service: https://services.arcgis.com/F7DSX1DSNSiWmOqh/arcgis/rest/services/Temp_ROI/FeatureServer
- Layer: `Temperature (Heat)` (`esriGeometryPolygon`)
- Owner: `rob_mcdonald@tnc.org_TNC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
