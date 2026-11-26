# Federal Emergency Management Agency Regions — FEMA Regions

WorldWideView Rust data-source package for `arcgis.03e2a793112e.l0`.

ArcGIS FeatureServer layer 'FEMA_Regions' from 'Federal Emergency Management Agency Regions'. This feature layer, utilizing data from the Federal Emergency Management Agency, provides information on the agency's administrative regions in the United States. This layer is checked annually for updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=03e2a793112e46fb8d5189daa7fd5d22
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/FEMA_Regions_1/FeatureServer
- Layer: `FEMA_Regions` (`esriGeometryPolygon`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
