# Food Insecurity, New Mexico, Counties, 2015 — Foodinsco15

WorldWideView Rust data-source package for `arcgis.7ce7e2147d2a.l0`.

ArcGIS FeatureServer layer 'FOODINSCO15' from 'Food Insecurity, New Mexico, Counties, 2015'. Map the Meal Gap's food insecurity rates are determined using county data from the Current Population Survey on individuals in food insecure households and other sources. THIS LAYER REPLACES FOODINSCO (2012).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7ce7e2147d2a4a6faeab9dc68a19b291
- Service: https://services.arcgis.com/LGtNQDlIZBdntoA9/arcgis/rest/services/FOODINSCO15/FeatureServer
- Layer: `FOODINSCO15` (`esriGeometryPolygon`)
- Owner: `EMcRae_NMCDC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
