# SBNF Rec & Fire — San Bernardino NF Trails

WorldWideView Rust data-source package for `arcgis.2ab8155113da.l0`.

ArcGIS FeatureServer layer 'San_Bernardino_NF_Trails' from 'SBNF Rec & Fire: San Bernardino National Forest Trails'. This is polyline layer that contains San Bernardino National Forest select Trails for the PSW research station recreation displacement project.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2ab8155113da400aab5e476498088433
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/San_Bernardino_NF_Trails/FeatureServer
- Layer: `San_Bernardino_NF_Trails` (`esriGeometryPolyline`)
- Owner: `USFS_PSWResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
