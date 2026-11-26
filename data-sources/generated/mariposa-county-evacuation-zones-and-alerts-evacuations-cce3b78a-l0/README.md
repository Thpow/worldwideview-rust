# Mariposa County Evacuation Zones and Alerts — Evacuations

WorldWideView Rust data-source package for `arcgis.cce3b78a50a4.l0`.

ArcGIS FeatureServer layer 'Evacuations' from 'Mariposa County Evacuation Zones and Alerts'. This service provides real-time and historical evacuation zone information and emergency alerts for Mariposa County, California to support public safety and emergency response.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cce3b78a50a4448599f0dee9b8fd0ef6
- Service: https://services2.arcgis.com/wEula7SYiezXcdRv/arcgis/rest/services/Public_Evacuations_(Live_Feed)/FeatureServer
- Layer: `Evacuations` (`esriGeometryPolygon`)
- Owner: `bogren_MariposaCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
