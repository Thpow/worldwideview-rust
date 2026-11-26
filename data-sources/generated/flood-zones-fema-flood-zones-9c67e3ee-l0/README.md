# Flood Zones: FEMA Flood Zones

WorldWideView Rust data-source package for `arcgis.9c67e3eeb800.l0`.

ArcGIS FeatureServer layer 'FEMA Flood Zones' from 'Flood Zones'. Federal Emergency Management Agency (FEMA) created a digital Flood Insurance Rate Map for the Hillsborough County. The FIRM is the basis for floodplain...

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9c67e3eeb8004b82a0007326e86af7d8
- Service: https://services.arcgis.com/apTfC6SUmnNfnxuF/arcgis/rest/services/Flood_Zones/FeatureServer
- Layer: `FEMA Flood Zones` (`esriGeometryPolygon`)
- Owner: `HillsboroughCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
