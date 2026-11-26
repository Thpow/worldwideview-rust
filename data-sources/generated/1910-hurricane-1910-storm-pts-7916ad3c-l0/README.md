# 1910 Hurricane — 1910 Storm pts

WorldWideView Rust data-source package for `arcgis.7916ad3c8c1a.l0`.

ArcGIS FeatureServer layer '1910_Storm_pts' from '1910_Hurricane'. 1848 September hurricane which impacted the Florida Keys

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7916ad3c8c1a4e478f71b6ada62bf9bb
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/1910_Hurricane/FeatureServer
- Layer: `1910_Storm_pts` (`esriGeometryPoint`)
- Owner: `NWS.KEY_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
