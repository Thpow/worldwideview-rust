# ANF Rec & Fire — ANF Trails

WorldWideView Rust data-source package for `arcgis.0fec724e906e.l0`.

ArcGIS FeatureServer layer 'ANF_Trails' from 'ANF Rec & Fire: Angeles National Forest Trails'. This is polyline layer that contains Angeles National Forest trails for the PSW research station recreation displacement project.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0fec724e906e458a8210866604d01395
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/ANF_Trails/FeatureServer
- Layer: `ANF_Trails` (`esriGeometryPolyline`)
- Owner: `USFS_PSWResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
