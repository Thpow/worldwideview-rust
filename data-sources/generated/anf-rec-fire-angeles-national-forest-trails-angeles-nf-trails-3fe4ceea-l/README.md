# ANF Rec & Fire — Angeles NF Trails

WorldWideView Rust data-source package for `arcgis.3fe4ceea097e.l0`.

ArcGIS FeatureServer layer 'Angeles_NF_Trails' from 'ANF Rec & Fire: Angeles National Forest Trails'. This is polyline layer that contains Angeles National Forest trails for the PSW research station recreation displacement project.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3fe4ceea097e4af4a0d3adfe62de2ddd
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/Angeles_NF_Trails/FeatureServer
- Layer: `Angeles_NF_Trails` (`esriGeometryPolyline`)
- Owner: `USFS_PSWResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
