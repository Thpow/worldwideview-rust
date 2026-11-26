# Water Service Disruption Public — Active

WorldWideView Rust data-source package for `arcgis.0903ad81c118.l0`.

ArcGIS FeatureServer layer 'Active' from 'Water Service Disruption Public'. City of Panama City Beach Water Utility service disruption locations (for public viewing).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0903ad81c1184c1ea2ff14307efdd18b
- Service: https://gis.pcbfl.gov/server/rest/services/Water_Utilities/Water_Service_Disruption_Public/FeatureServer
- Layer: `Active` (`esriGeometryPolygon`)
- Owner: `arcgis_pcbfl`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
