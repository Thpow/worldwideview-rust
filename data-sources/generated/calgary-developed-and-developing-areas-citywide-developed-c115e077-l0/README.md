# Calgary Developed and Developing Areas — Citywide Developed

WorldWideView Rust data-source package for `arcgis.c115e0771432.l0`.

ArcGIS FeatureServer layer 'CITYWIDE_DEVELOPED' from 'Calgary Developed and Developing Areas'. Data is intended to provide location and graphic representation of the Developed/Developing areas within the City of Calgary Limits for Public consumption.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c115e077143242d48cb0fba44fda6e3b
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/CALGARY_DEVELOPED_DEVELOPING/FeatureServer
- Layer: `CITYWIDE_DEVELOPED` (`esriGeometryPolygon`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
