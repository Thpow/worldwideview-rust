# Career Map Data — OutputData

WorldWideView Rust data-source package for `arcgis.323e85dcbcd2.l0`.

ArcGIS FeatureServer layer 'OutputData' from 'Career Map Data'. Point Feature Layer of all open and outreach employment opportunities for the USDA Forest Service. This is the data source for the Forest Service Career Map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=323e85dcbcd24f1c96dffdb9be69299f
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/Career_Map_Data_NEW_(view)/FeatureServer
- Layer: `OutputData` (`esriGeometryPoint`)
- Owner: `BusOps_Hiring_Events_usfs`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
