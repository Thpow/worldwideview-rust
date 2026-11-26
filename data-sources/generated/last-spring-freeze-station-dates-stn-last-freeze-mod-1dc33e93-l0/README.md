# Last Spring Freeze Station Dates — stn last freeze mod

WorldWideView Rust data-source package for `arcgis.1dc33e93209d.l0`.

ArcGIS FeatureServer layer 'stn_last_freeze_mod' from 'Last Spring Freeze Station Dates'. These features are derived from data based on NOAA NCEI U.S. Climate Normals. They are intended for a supporting layer popup in the map and application titled: Average date of last spring freeze (1991-2020). 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1dc33e93209d4cddb66fb140737fbfbe
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/stn_last_freeze_mod/FeatureServer
- Layer: `stn_last_freeze_mod` (`esriGeometryPoint`)
- Owner: `oar.cee_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
