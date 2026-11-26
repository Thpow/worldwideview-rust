# Hate Map2 — UMD Terrorism GeoData XY Table To Point

WorldWideView Rust data-source package for `arcgis.cf0341b0faa2.l0`.

ArcGIS FeatureServer layer 'UMD_Terrorism_GeoData_XYTableToPoint' from 'Hate Map2_WFL1'. This map shows data from FBI Hate Crimes, SPLC Hate Groups, ADL Extremism Events, and UMD Terrorist Events from 2000-2020

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cf0341b0faa24815b8fe947c53211f8c
- Service: https://services6.arcgis.com/tuxY7TQIaDhLWARO/arcgis/rest/services/Hate_Map2_WFL1/FeatureServer
- Layer: `UMD_Terrorism_GeoData_XYTableToPoint` (`esriGeometryPoint`)
- Owner: `IDM802151719_ohiostate`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
