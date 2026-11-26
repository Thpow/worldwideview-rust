# Schools — School Locations

WorldWideView Rust data-source package for `arcgis.f5a737a3257f.l0`.

ArcGIS FeatureServer layer 'School Locations' from 'Schools'. School Data for REACH

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f5a737a3257f4bbd8ed115f273200d53
- Service: https://services5.arcgis.com/zh4IrtLvSvA0sfub/arcgis/rest/services/Schools/FeatureServer
- Layer: `School Locations` (`esriGeometryPoint`)
- Owner: `nharris_mcpa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
