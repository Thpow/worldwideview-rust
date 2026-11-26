# Global Disaster Alerts and Coordination System Feed — Global Disaster Events Feed

WorldWideView Rust data-source package for `arcgis.773f1e5e4705.l0`.

ArcGIS FeatureServer layer 'Global Disaster Events Feed' from 'Global Disaster Alerts and Coordination System Feed'. Real-time global disaster event feed from the Global Disaster Alerts and Coordination System providing comprehensive incident data and severity alerts worldwide.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=773f1e5e470546be897bab4acd1d4a7d
- Service: https://services6.arcgis.com/u2Q4oAfciDZpDAD8/arcgis/rest/services/GDACSfeed/FeatureServer
- Layer: `Global Disaster Events Feed` (`esriGeometryPoint`)
- Owner: `AStanko@esri.com_geoxc_demox`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
