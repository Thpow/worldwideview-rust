# CNF Rec & Fire — CNF Roads (USFS PSW Research Station)

WorldWideView Rust data-source package for `arcgis.de5098f4165d.l0`.

ArcGIS FeatureServer layer 'CNF_Roads' from 'CNF Rec & Fire: Cleveland National Forest Roads'. This is polyline layer that contains Cleveland National Forest roads for the PSW research station recreation displacement project.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=de5098f4165d4917b045313d86d167cb
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/CNF_Roads/FeatureServer
- Layer: `CNF_Roads` (`esriGeometryPolyline`)
- Owner: `USFS_PSWResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
