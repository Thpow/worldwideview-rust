# OS Open Rivers with CaBA Partnership ID — OS Open Rivers

WorldWideView Rust data-source package for `arcgis.6416a6f3d61a.l0`.

ArcGIS FeatureServer layer 'OS Open Rivers' from 'OS Open Rivers with CaBA Partnership ID'. OS Open Rivers (England and Wales) with English and cross-border Catchment-Based Approach partnerships identified. 144,000km of watercourses, including freshwater rivers, tidal estuaries and canals. Please note: This layer is being retired and we now recommend using the Open River Network with CaBA ID. This is a topologically corrected and quality 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6416a6f3d61a44c0bd9cfd6ba5a42c57
- Service: https://services3.arcgis.com/Bb8lfThdhugyc4G3/arcgis/rest/services/OSOpenRiversCaBA2017/FeatureServer
- Layer: `OS Open Rivers` (`esriGeometryPolyline`)
- Owner: `alfie.kelly@theriverstrust`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
