# CNF Rec & Fire — CNF Priority Roads (USFS PSW Research Station)

WorldWideView Rust data-source package for `arcgis.db0c5f0aa383.l0`.

ArcGIS FeatureServer layer 'CNF_Priority_Roads' from 'CNF Rec & Fire: Cleveland National Forest Priority Roads'. This is polyline layer that contains Cleveland National Forest select priority roads for the PSW research station recreation displacement project.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=db0c5f0aa38348aab1130d24c2e69110
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/CNF_Priority_Roads/FeatureServer
- Layer: `CNF_Priority_Roads` (`esriGeometryPolyline`)
- Owner: `USFS_PSWResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
