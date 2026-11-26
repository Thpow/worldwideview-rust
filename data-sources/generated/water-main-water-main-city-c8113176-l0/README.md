# Water Main — WATER MAIN CITY

WorldWideView Rust data-source package for `arcgis.c8113176539f.l0`.

ArcGIS FeatureServer layer 'WATER_MAIN_CITY' from 'Water Main'. City of Calgary water mains

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c8113176539f495fbeeed5027db216d7
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/Water_Main/FeatureServer
- Layer: `WATER_MAIN_CITY` (`esriGeometryPolyline`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
