# coldest day 2020 normals

WorldWideView Rust data-source package for `arcgis.c915d43d7007.l0`.

ArcGIS FeatureServer layer 'coldest_day_2020_normals' from 'Coldest Day of the Year on Average (1991-2020) - point data'. These data show the coldest days of the year, on average, throughout the United States based on the latest U.S. Climate Normals (1991-2020) from the NOAA National Centers for Environmental Information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c915d43d700747bcb3d81dcaabc797a9
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/coldest_day_2020_normals/FeatureServer
- Layer: `coldest_day_2020_normals` (`esriGeometryPoint`)
- Owner: `oar.cee_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
