# Defence Zone

WorldWideView Rust data-source package for `arcgis.8131f268e312.l4`.

ArcGIS FeatureServer layer 'Defence_Zone' from 'Military_Map_Index_14022023_gdb'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8131f268e3124ef6aed2ec0db008633e
- Service: https://services1.arcgis.com/wfNKYeHsOyaFyPw3/arcgis/rest/services/Military_Map_Index_14022023_gdb/FeatureServer
- Layer: `Defence_Zone` (`esriGeometryPolyline`)
- Owner: `geoscienceaustralia`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
