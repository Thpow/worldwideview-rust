# NRS Latest FTG — NRS FTG Current

WorldWideView Rust data-source package for `arcgis.56ef35bded56.l0`.

ArcGIS FeatureServer layer 'NRS_FTG_Current' from 'NRS_LATEST_FTG'. This spatial layer and table provide estimates of forest land area by inventory unit in support of USDA Forest Service Northern Research Station Forest Inventory and Analysis 5-year reporting.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=56ef35bded56489ab1343284c44958b0
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/NRS_LATEST_FTG/FeatureServer
- Layer: `NRS_FTG_Current` (`esriGeometryPolygon`)
- Owner: `USFS_NRS_FIA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
