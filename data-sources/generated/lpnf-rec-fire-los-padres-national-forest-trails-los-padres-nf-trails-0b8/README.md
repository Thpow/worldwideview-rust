# LPNF Rec & Fire — Los Padres NF Trails

WorldWideView Rust data-source package for `arcgis.0b8ab80f57ed.l0`.

ArcGIS FeatureServer layer 'Los_Padres_NF_Trails' from 'LPNF Rec & Fire: Los Padres National Forest Trails'. This is polyline layer that contains Los Padres National Forest trails for the PSW research station recreation displacement project.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0b8ab80f57ed46b29030140c86b6fc37
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/Los_Padres_NF_Trails/FeatureServer
- Layer: `Los_Padres_NF_Trails` (`esriGeometryPolyline`)
- Owner: `USFS_PSWResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
