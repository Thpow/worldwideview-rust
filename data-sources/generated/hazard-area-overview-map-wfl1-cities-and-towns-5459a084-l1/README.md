# Hazard Area Overview Map — Cities and Towns

WorldWideView Rust data-source package for `arcgis.5459a0848404.l1`.

ArcGIS FeatureServer layer 'Cities and Towns' from 'Hazard Area Overview Map_WFL1'. Core map for the Hazard Area Overview in DR-4655-MT's Incident Journal. This map is intended to host situational awareness information, such as stream gauges, weather alerts, and weather forecasts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5459a0848404423faa78194b94ed8fef
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/Hazard_Area_Overview_Map_WFL1/FeatureServer
- Layer: `Cities and Towns` (`esriGeometryPoint`)
- Owner: `FEMA_Region8_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
