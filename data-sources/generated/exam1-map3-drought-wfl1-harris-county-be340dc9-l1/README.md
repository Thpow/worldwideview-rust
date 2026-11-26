# Exam1 Map3 Drought — Harris County

WorldWideView Rust data-source package for `arcgis.be340dc95bd9.l1`.

ArcGIS FeatureServer layer 'Harris_County' from 'Exam1_Map3_Drought_WFL1'. U.S. Drought Monitor conditions for 6 Sep 2011, 29 Aug 2017 and 1 Sep 2026, showing drought severity across Texas and Harris County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=be340dc95bd94aa58f0e56aa4ba4f59a
- Service: https://services1.arcgis.com/qr14biwnHA6Vis6l/arcgis/rest/services/Exam1_Map3_Drought_WFL1/FeatureServer
- Layer: `Harris_County` (`esriGeometryPolygon`)
- Owner: `ruksana_.faizal@tamu.edu_tamu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
