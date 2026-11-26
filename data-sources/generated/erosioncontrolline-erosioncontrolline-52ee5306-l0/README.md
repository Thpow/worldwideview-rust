# Erosion Control Line

WorldWideView Rust data-source package for `arcgis.52ee53067e21.l0`.

ArcGIS FeatureServer layer 'ErosionControlLine' from 'ErosionControlLine'. 1998 "Panama City" and 1999 "Carillon Beach/ Pinnavle Port Beach" Erosion Control Lines (ECL)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=52ee53067e21430c95b0d081ed2ef3c3
- Service: https://services1.arcgis.com/QB0VWfqR9MD4lF0F/arcgis/rest/services/ErosionControlLine/FeatureServer
- Layer: `ErosionControlLine` (`esriGeometryPolyline`)
- Owner: `BayCounty_GISadmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
