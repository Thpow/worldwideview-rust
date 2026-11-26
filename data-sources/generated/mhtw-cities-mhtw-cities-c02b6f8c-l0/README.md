# MHTW_Cities: MHTW_Cities

WorldWideView Rust data-source package for `arcgis.c02b6f8c7511.l0`.

ArcGIS FeatureServer layer 'MHTW_Cities' from 'MHTW_Cities'. Western North Carolina cities providing public access to trout streams that run through them as part of the Mountain Heritage Trout Waters program to encourage trout fishing as a heritage tourism activity.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c02b6f8c751149ed81c7c931ea3fa434
- Service: https://services1.arcgis.com/YfqBAUM5nWR3yhGP/arcgis/rest/services/MHTW_Cities/FeatureServer
- Layer: `MHTW_Cities` (`esriGeometryPoint`)
- Owner: `ncwildlife.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
