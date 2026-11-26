# Live Stream Gauges — Gauge Locations

WorldWideView Rust data-source package for `arcgis.fb7ee8eed8bf.l0`.

ArcGIS FeatureServer layer 'GaugeLocations' from 'Live Stream Gauges'. This map layer links to the Napa County real-time rainfall and river-stream data network. https://napa.onerain.com/

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fb7ee8eed8bf44509b632b051056c4c5
- Service: https://services7.arcgis.com/KOo4Jz7pYsnV49c8/arcgis/rest/services/Live_Stream_Gauges/FeatureServer
- Layer: `GaugeLocations` (`esriGeometryPoint`)
- Owner: `msnyder_infolsce`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
