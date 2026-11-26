# County Boundary (CMask OKForestry)

WorldWideView Rust data-source package for `arcgis.8913d5860e65.l58`.

ArcGIS FeatureServer layer 'CountyBoundary' from 'County Boundary'. U.S. Counties (Generalized) provides 2010 U.S. Census demographic information, 2012 Census of Agriculture information, and generalized county boundaries to improve draw performance and be used effectively at a national level. This layer has been modified for the use of the Oklahoma Forestry Services GIS Department.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8913d5860e654cb0987f2de4374578cc
- Service: https://services3.arcgis.com/yrIZ0Nv0mSGTWJsH/arcgis/rest/services/County_Boundary/FeatureServer
- Layer: `CountyBoundary` (`esriGeometryPolygon`)
- Owner: `CMask_OKForestry`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
