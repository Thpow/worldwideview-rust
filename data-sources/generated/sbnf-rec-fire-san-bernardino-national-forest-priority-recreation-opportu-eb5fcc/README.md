# SBNF Rec & Fire — SB National Forest Priority Recreatio (USFS PSW Research Station)

WorldWideView Rust data-source package for `arcgis.3f7e54f294c2.l0`.

ArcGIS FeatureServer layer 'SB_National_Forest_Priority_Recreation_Opportunities' from 'SBNF Rec & Fire: San Bernardino National Forest Priority Recreation Opportunities'. This is a point layer of priority recreation opportunity locations in San Bernardino National Forest for the PSW Research Station Recreation Displacement Project

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3f7e54f294c24068b56d464b58bc7768
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/SB_National_Forest_Priority_Recreation_Opportunities/FeatureServer
- Layer: `SB_National_Forest_Priority_Recreation_Opportunities` (`esriGeometryPoint`)
- Owner: `USFS_PSWResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
