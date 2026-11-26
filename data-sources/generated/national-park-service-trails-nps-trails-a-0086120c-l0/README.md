# National Park Service Trails — NPS Trails A

WorldWideView Rust data-source package for `arcgis.0086120c2bda.l0`.

ArcGIS FeatureServer layer 'NPS_Trails_A' from 'National Park Service Trails'. This feature layer, utilizing data from the National Park Service, displays National Park trails within the United States. This layer is checked weekly for updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0086120c2bda4f929a931147a4c6f542
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/National_Park_Service_Trails/FeatureServer
- Layer: `NPS_Trails_A` (`esriGeometryPolyline`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
