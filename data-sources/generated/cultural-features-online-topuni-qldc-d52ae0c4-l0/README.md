# Cultural Features Online — Topuni QLDC

WorldWideView Rust data-source package for `arcgis.d52ae0c40ccc.l0`.

ArcGIS FeatureServer layer 'Topuni_QLDC' from 'Cultural_Features_Online'. This map contains Topuni areas, Nohoanga areas, Statutory Acknowledgement areas identified in the Ngai Tahu Claims Settlement Act 1998 and based on maps from the Deed of Settlement (QLDC region only). They form part of QLDC District Plan Review 2015.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d52ae0c40ccc404ebdb9ae8c9892aaff
- Service: https://services1.arcgis.com/9YyqaQtDdDR8tupG/arcgis/rest/services/Cultural_Features_Online/FeatureServer
- Layer: `Topuni_QLDC` (`esriGeometryPolygon`)
- Owner: `Scott.Turnbull_QLDC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
