# ANF Rec & Fire — ANF priority trails (USFS PSW Research Station)

WorldWideView Rust data-source package for `arcgis.37701a6ab1f2.l0`.

ArcGIS FeatureServer layer 'ANF_priority_trails' from 'ANF Rec & Fire: Angeles National Forest Priority Trails'. This is polyline layer that contains Angeles National Forest select priority trails for the PSW research station recreation displacement project.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=37701a6ab1f24ff99af96bf1a92a014b
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/ANF_priority_trails/FeatureServer
- Layer: `ANF_priority_trails` (`esriGeometryPolyline`)
- Owner: `USFS_PSWResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
