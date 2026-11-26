# 2023 Connecticut Buildings — CT Buildings 2023 Merged

WorldWideView Rust data-source package for `arcgis.1fc1468133cc.l0`.

ArcGIS FeatureServer layer 'CT_Buildings_2023_Merged' from '2023 Connecticut Buildings'. This data set has all the 2d building footprints within the State of Connecticut, greater than 100 square feet in size. This data set is derived from the 2023 Lidar capture and was created by automated methods only, and not visually rendered. Consequently, some limited systematic errors occur where trees overhang buildings or when buildings are adj

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1fc1468133cc4080a9cd8d64c49c8b2d
- Service: https://services3.arcgis.com/3FL1kr7L4LvwA2Kb/arcgis/rest/services/CT_Buildings/FeatureServer
- Layer: `CT_Buildings_2023_Merged` (`esriGeometryPolygon`)
- Owner: `ctgisoffice`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
