# Fireline Engagement — Line Engmt 17 25

WorldWideView Rust data-source package for `arcgis.5708b8ceee97.l8`.

ArcGIS FeatureServer layer 'Line_Engmt_17_25' from 'Fireline Engagement'. The Fireline QAQC GIS product is a tool developed by Alexander Arkowitz (Colorado State University/USFS Contractor) and Matt Thompson (US Forest Service Rocky Mountain Research Station). It aims to provide properly QAQCed fireline data suitable for environmental modeling. The tool utilizes the National Interagency Fire Center's National Incident Fe

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5708b8ceee9745ec8941997446af95db
- Service: https://services1.arcgis.com/KNdRU5cN6ENqCTjk/arcgis/rest/services/Fireline_Engagement/FeatureServer
- Layer: `Line_Engmt_17_25` (`esriGeometryPolyline`)
- Owner: `arkowitz_CSUesri`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
