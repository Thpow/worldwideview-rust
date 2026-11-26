# Flash Flooding Points — Urban flood events

WorldWideView Rust data-source package for `arcgis.7ff689e43543.l0`.

ArcGIS FeatureServer layer 'Urban_flood_events' from 'Flash_Flooding_Points'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7ff689e435434068885e7cbf7d1440c0
- Service: https://services1.arcgis.com/hLJbHVT9ZrDIzK0I/arcgis/rest/services/Flash_Flooding_Points/FeatureServer
- Layer: `Urban_flood_events` (`esriGeometryPoint`)
- Owner: `sren_ANGP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
