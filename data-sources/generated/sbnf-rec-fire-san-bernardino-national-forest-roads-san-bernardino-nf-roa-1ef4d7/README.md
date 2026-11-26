# SBNF Rec & Fire — San Bernardino NF Roads (USFS PSW Research Station)

WorldWideView Rust data-source package for `arcgis.1c43c7cbfec3.l0`.

ArcGIS FeatureServer layer 'San_Bernardino_NF_Roads' from 'SBNF Rec & Fire: San Bernardino National Forest Roads'. This is polyline layer that contains San Bernardino National Forest select Roads for the PSW research station recreation displacement project.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1c43c7cbfec34eff9d61c91abea1e676
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/San_Bernardino_NF_Roads/FeatureServer
- Layer: `San_Bernardino_NF_Roads` (`esriGeometryPolyline`)
- Owner: `USFS_PSWResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
