# USCB County Boundary: County Boundary

WorldWideView Rust data-source package for `arcgis.cb1405409e40.l0`.

ArcGIS FeatureServer layer 'County Boundary' from 'USCB County Boundary'. This dataset provides boundary information for Montgomery County sourced from the US Census Bureau's TIGER/Line data. The county boundary delineates the geographic extent of Montgomery County, Texas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cb1405409e404d2d8e48453a21ea4d38
- Service: https://services1.arcgis.com/PRoAPGnMSUqvTrzq/arcgis/rest/services/CountyBoundary/FeatureServer
- Layer: `County Boundary` (`esriGeometryPolygon`)
- Owner: `GIS.Data_MOCO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
