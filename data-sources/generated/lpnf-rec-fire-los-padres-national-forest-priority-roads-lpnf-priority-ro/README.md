# LPNF Rec & Fire — LPNF Priority Roads

WorldWideView Rust data-source package for `arcgis.c376788634e1.l0`.

ArcGIS FeatureServer layer 'LPNF_Priority_Roads' from 'LPNF Rec & Fire: Los Padres National Forest Priority Roads'. This is polyline layer that contains Los Padres National Forest select priority roads for the PSW research station recreation displacement project.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c376788634e14372af6645ee7278a4d0
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/LPNF_Priority_Roads/FeatureServer
- Layer: `LPNF_Priority_Roads` (`esriGeometryPolyline`)
- Owner: `USFS_PSWResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
