# Historic Data - Flash Flood Warnings Time-enabled — Flash Flood Warnings

WorldWideView Rust data-source package for `arcgis.a08586c2758c.l0`.

ArcGIS FeatureServer layer 'Flash Flood Warnings' from 'Historic Data - Flash Flood Warnings Time-enabled'. This is an extract of HISTORIC Flash Flood Warnings for September 2013, clipped by the NCR Region. The source is https://mesonet.agron.iastate.edu/request/gis/watchwarn.phtml. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a08586c2758c4a27b2253f636ab326fc
- Service: https://services.arcgis.com/0ZRg6WRC7mxSLyKX/arcgis/rest/services/COTTX18_HistoricData_NCR_WWA_September/FeatureServer
- Layer: `Flash Flood Warnings` (`esriGeometryPolygon`)
- Owner: `pdoherty_napsg`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
