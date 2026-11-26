# ANF Rec & Fire — Angeles NF Roads

WorldWideView Rust data-source package for `arcgis.eb6769a2afac.l0`.

ArcGIS FeatureServer layer 'Angeles_NF_Roads' from 'ANF Rec & Fire: Angeles National Forest Roads'. This is polyline layer that contains Angeles National Forest roads for the PSW research station recreation displacement project.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=eb6769a2afac4eaabd38c0ea3ecc906a
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/Angeles_NF_Roads/FeatureServer
- Layer: `Angeles_NF_Roads` (`esriGeometryPolyline`)
- Owner: `USFS_PSWResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
