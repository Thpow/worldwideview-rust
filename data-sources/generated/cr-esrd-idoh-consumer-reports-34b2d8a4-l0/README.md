# CR ESRD — IDOH Consumer Reports

WorldWideView Rust data-source package for `arcgis.34b2d8a4f471.l0`.

ArcGIS FeatureServer layer 'IDOH Consumer Reports' from 'CR ESRD'. This is a public view version of a geospatial dataset containing information for End-Stage Renal Disease (Dialysis) facilities regulated and licensed by the Indiana Department of Health Consumer Regulation division.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=34b2d8a4f47149e4abbbe12f0837fc3e
- Service: https://services5.arcgis.com/f2aRfVsQG7TInso2/arcgis/rest/services/CR_ESRD/FeatureServer
- Layer: `IDOH Consumer Reports` (`esriGeometryPoint`)
- Owner: `GIS_IDOH`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
