# Shelters (USFS Region04 BTNF)

WorldWideView Rust data-source package for `arcgis.f14c849c082a.l0`.

ArcGIS FeatureServer layer 'Shelters' from 'Wyoming State Snowmobile Trails - Winter 2020-2021 (Public Read Only View)'. Wyoming State Snowmobile Trails feature service is comprised of groomed and ungroomed snowmobile trails, parking areas, shelters and other business points.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f14c849c082a4c768fe089ed64d27339
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/Wyoming_State_Snowmobile_Trails_(Public_Read_Only_View)/FeatureServer
- Layer: `Shelters` (`esriGeometryPoint`)
- Owner: `USFSRegion04_BTNF`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
