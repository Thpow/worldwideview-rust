# LPNF Rec & Fire — LPNF Planned Trails (USFS PSW Research Station)

WorldWideView Rust data-source package for `arcgis.1b6225471e48.l0`.

ArcGIS FeatureServer layer 'LPNF_Planned_Trails' from 'LPNF Rec & Fire: Los Padres National Forest Planned Trails'. This is polyline layer that contains Los Padres National Forest select planned trails for the PSW research station recreation displacement project.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1b6225471e484382a5b4c3d20898d4cb
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/LPNF_Planned_Trails/FeatureServer
- Layer: `LPNF_Planned_Trails` (`esriGeometryPolyline`)
- Owner: `USFS_PSWResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
