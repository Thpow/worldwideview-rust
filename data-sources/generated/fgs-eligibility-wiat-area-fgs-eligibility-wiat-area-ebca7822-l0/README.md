# FGS Eligibility WIAT Area

WorldWideView Rust data-source package for `arcgis.ebca782274a1.l0`.

ArcGIS FeatureServer layer 'FGS_Eligibility_WIAT_Area' from 'FGS Eligibility WIAT Area'. The WIAT Programme provides the focus for Scottish Forestry’s work on improving quality of life in towns and cities. This dataset is based on National Records for Scotland 2012 population estimate data and the associated settlement boundaries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ebca782274a1412eb4e8780ea10dd492
- Service: https://services9.arcgis.com/RCPJF8Z8BrfjscvL/arcgis/rest/services/FGS_Eligibility_WIAT_Area/FeatureServer
- Layer: `FGS_Eligibility_WIAT_Area` (`esriGeometryPolygon`)
- Owner: `Scottish.Forestry`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
