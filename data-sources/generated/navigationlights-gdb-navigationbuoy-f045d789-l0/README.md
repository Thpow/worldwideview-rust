# navigation Lights — navigation Buoy

WorldWideView Rust data-source package for `arcgis.f045d7898227.l0`.

ArcGIS FeatureServer layer 'navigationBuoy' from 'navigationLights_gdb'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f045d78982274016868590723520acf7
- Service: https://services8.arcgis.com/V9zL6jzLdVCgrx6S/arcgis/rest/services/navigationLights_gdb/FeatureServer
- Layer: `navigationBuoy` (`esriGeometryPoint`)
- Owner: `matthewj_napierport`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
