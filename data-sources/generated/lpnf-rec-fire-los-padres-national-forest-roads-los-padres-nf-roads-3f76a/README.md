# LPNF Rec & Fire — Los Padres NF Roads

WorldWideView Rust data-source package for `arcgis.3f76a10caba7.l0`.

ArcGIS FeatureServer layer 'Los_Padres_NF_Roads' from 'LPNF Rec & Fire: Los Padres National Forest Roads'. This is polyline layer that contains Los Padres National Forest roads for the PSW research station recreation displacement project.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3f76a10caba74321953c7529ea454df4
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/Los_Padres_NF_Roads/FeatureServer
- Layer: `Los_Padres_NF_Roads` (`esriGeometryPolyline`)
- Owner: `USFS_PSWResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
