# LPNF Rec & Fire — LPNF Priority Trail (USFS PSW Research Station)

WorldWideView Rust data-source package for `arcgis.17696769cb5e.l0`.

ArcGIS FeatureServer layer 'LPNF_Priority_Trail' from 'LPNF Rec & Fire: Los Padres National Forest Priority Trails'. This is polyline layer that contains Los Padres National Forest select priority trails for the PSW research station recreation displacement project.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=17696769cb5e44cdae90ec13da802ccd
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/LPNF_Priority_Trail/FeatureServer
- Layer: `LPNF_Priority_Trail` (`esriGeometryPolyline`)
- Owner: `USFS_PSWResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
