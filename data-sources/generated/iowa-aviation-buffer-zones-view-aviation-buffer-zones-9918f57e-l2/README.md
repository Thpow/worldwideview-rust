# Iowa Aviation Buffer Zones View — Aviation Buffer Zones

WorldWideView Rust data-source package for `arcgis.9918f57ef851.l2`.

ArcGIS FeatureServer layer 'Aviation Buffer Zones' from 'Iowa Aviation Buffer Zones View'. Iowa DOT aviation buffer zone features for Iowa, including airport-related attributes such as FAA code, name, city, ownership, use type, and buffer distance.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9918f57ef851468c9becbc376caeb054
- Service: https://services.arcgis.com/8lRhdTsQyJpO52F1/arcgis/rest/services/Airports_Zones_5K_10K_20K_View/FeatureServer
- Layer: `Aviation Buffer Zones` (`esriGeometryPolygon`)
- Owner: `IowaDOT_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
