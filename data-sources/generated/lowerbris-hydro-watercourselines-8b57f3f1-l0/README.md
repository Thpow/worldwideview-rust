# LowerBris Hydro — watercourselines

WorldWideView Rust data-source package for `arcgis.8b57f3f13dc0.l0`.

ArcGIS FeatureServer layer 'watercourselines' from 'LowerBris_Hydro'. Lower Brisbane map journal: Hydrology v0

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8b57f3f13dc04ff6a5f93bb23ac19936
- Service: https://services1.arcgis.com/HrMiNYsSqqPpLTDE/arcgis/rest/services/LowerBris_Hydro/FeatureServer
- Layer: `watercourselines` (`esriGeometryPolyline`)
- Owner: `wetlands_qgsp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
