# SBNF Rec & Fire — SBNF Priority trails (USFS PSW Research Station)

WorldWideView Rust data-source package for `arcgis.6d5d7e7baa39.l0`.

ArcGIS FeatureServer layer 'SBNF_Priority_trails' from 'SBNF Rec & Fire: San Bernardino National Forest Priority Trails'. This is polyline layer that contains San Bernardino National Forest select priority trails for the PSW research station recreation displacement project.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6d5d7e7baa39426f9df0c0329925f165
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/SBNF_Priority_trails/FeatureServer
- Layer: `SBNF_Priority_trails` (`esriGeometryPolyline`)
- Owner: `USFS_PSWResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
