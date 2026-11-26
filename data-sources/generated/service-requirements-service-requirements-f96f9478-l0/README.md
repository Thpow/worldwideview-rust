# Service Requirements: Service Requirements

WorldWideView Rust data-source package for `arcgis.f96f94789827.l0`.

ArcGIS FeatureServer layer 'Service Requirements' from 'Service Requirements'. Polygon representation of areas with Halifax Regional Municipality where municipal services are required for a subdivision as defined under Schedule "B" of the Regional Subdivision By-Law.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f96f947898274df4beb3c8cdbc7d2cae
- Service: https://services2.arcgis.com/11XBiaBYA9Ep0yNJ/arcgis/rest/services/Service_Requirements/FeatureServer
- Layer: `Service Requirements` (`esriGeometryPolygon`)
- Owner: `opendata_HRM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
