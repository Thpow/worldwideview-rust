# Broadband Score — States

WorldWideView Rust data-source package for `arcgis.61053b0c4000.l0`.

ArcGIS FeatureServer layer 'States' from 'Broadband Score'. This layer shows broadband availability for every neighborhood in the U.S. and outlying areas. It summarizes the Federal Communications Commission (FCC) Form 477 June 2021, data by transmission technology used and speeds offered at Census Block and larger areas. In addition to broadband coverage information, it supplies detailed demographics at fiv

- ArcGIS item: https://www.arcgis.com/home/item.html?id=61053b0c400047baba7ffab74dd94926
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/ArcGIS/rest/services/NBAM_Omnibus_v4b_Living_Atlas_gdb_View/FeatureServer
- Layer: `States` (`esriGeometryPolygon`)
- Owner: `dasbury_storymaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
