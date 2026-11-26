# 1909 Hurricane — 1909 Storm pts

WorldWideView Rust data-source package for `arcgis.8997236d193e.l0`.

ArcGIS FeatureServer layer '1909_Storm_pts' from '1909_Hurricane'. 1909 hurricane which impacted the Florida Keys

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8997236d193e429f951d99f911875eb3
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/1909_Hurricane/FeatureServer
- Layer: `1909_Storm_pts` (`esriGeometryPoint`)
- Owner: `NWS.KEY_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
