# Ownership Exposure — Total Land Exposed

WorldWideView Rust data-source package for `arcgis.6056159c23c8.l0`.

ArcGIS FeatureServer layer 'Total Land Exposed' from 'Ownership Exposure'. Layer of the percentage of total county area (square mile) in volcanic hazard zones. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6056159c23c844eabe64e9261f583898
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/Ownership_Exposure/FeatureServer
- Layer: `Total Land Exposed` (`esriGeometryPolygon`)
- Owner: `jpeters@usgs.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
