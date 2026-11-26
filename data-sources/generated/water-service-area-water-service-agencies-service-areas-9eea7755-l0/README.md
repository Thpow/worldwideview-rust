# Water Service Area — Water Service Agencies service areas

WorldWideView Rust data-source package for `arcgis.9eea77554b4d.l0`.

ArcGIS FeatureServer layer 'Water Service Agencies service areas' from 'Water Service Area'. Depicts the best available information on where water service is being provided and city, district, or association (serving a population of greater than 1,000) is providing this service. These boundaries often differ from the corporate boundaries, including water utlity district boundaries, which can be found in the DISTRICTS folder.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9eea77554b4d43b283fd81059f5a8d9f
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/WTR_SERV_AREA_271/FeatureServer
- Layer: `Water Service Agencies service areas` (`esriGeometryPolygon`)
- Owner: `KingCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
