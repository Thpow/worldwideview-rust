# Washington DC Forest Ownership

WorldWideView Rust data-source package for `arcgis.56821438fcec.l0`.

ArcGIS FeatureServer layer 'WashingtonDC_Forest_Ownership' from 'WashingtonDC_Forest_Ownership'. This layer displays the different ownership forests that overlay with the Urban Forest Patches. The layer displays the ownership forest types for Washington, D.C.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=56821438fcec4c7d9d82229093e74a53
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/WashingtonDC_Forest_Ownership/FeatureServer
- Layer: `WashingtonDC_Forest_Ownership` (`esriGeometryPolygon`)
- Owner: `USFSNorthResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
