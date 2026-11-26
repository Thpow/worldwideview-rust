# MetService Weather Alerts Feature Layer View (Prototype): CAP_Alert

WorldWideView Rust data-source package for `arcgis.b4967d1b25c3.l0`.

ArcGIS FeatureServer layer 'CAP_Alert' from 'MetService Weather Alerts Feature Layer View (Prototype)'. This is a live PROTOTYPE layer that shows MetService weather alerts by harvesting data from their common alerting protocol feed.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b4967d1b25c349edb1fa20a182568c19
- Service: https://services.arcgis.com/XTtANUDT8Va4DLwI/arcgis/rest/services/Metservice_Weather_Alerts/FeatureServer
- Layer: `CAP_Alert` (`esriGeometryPolygon`)
- Owner: `eaglegis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
