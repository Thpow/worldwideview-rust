# LA County Food Insecure Percentage — LA County Food Insecure

WorldWideView Rust data-source package for `arcgis.5a9a24ffad87.l0`.

ArcGIS FeatureServer layer 'LA_County_Food_Insecure' from 'LA_County_Food_Insecure_Percentage'. Los Angeles County from Gundersen, C., Strayer, M., Dewey, A., Hake, M., & Engelhard, E. (2023). Map the Meal Gap 2023: An Analysis of County and Congressional District Food Insecurity and County Food Cost in the United States in 2021. Feeding America.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5a9a24ffad87428f9b836e7b33b19ad7
- Service: https://services1.arcgis.com/ZIL9uO234SBBPGL7/arcgis/rest/services/LA_County_Food_Insecure_Percentage/FeatureServer
- Layer: `LA_County_Food_Insecure` (`esriGeometryPolygon`)
- Owner: `uscssi_research`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
