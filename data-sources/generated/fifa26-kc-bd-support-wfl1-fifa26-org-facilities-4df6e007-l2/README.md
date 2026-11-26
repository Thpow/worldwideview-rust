# FIFA26 KC BD Support — FIFA26 Org Facilities

WorldWideView Rust data-source package for `arcgis.4df6e007e7da.l2`.

ArcGIS FeatureServer layer 'FIFA26_Org_Facilities' from 'FIFA26 KC BD Support_WFL1'. Feature layer for Airspace Link (Kansas City, Missouri), AirHub Portal Stage.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4df6e007e7da4e92a58bc6b4ed3a9655
- Service: https://services5.arcgis.com/DzCDf9ACTMZgB0Wd/arcgis/rest/services/FIFA26_KC_BD_Support_WFL1/FeatureServer
- Layer: `FIFA26_Org_Facilities` (`esriGeometryPolygon`)
- Owner: `jacob.hogue_ASL_PROD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
