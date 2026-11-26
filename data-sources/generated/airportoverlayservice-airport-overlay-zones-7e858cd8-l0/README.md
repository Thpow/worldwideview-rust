# Airport Overlay Service — Airport Overlay Zones

WorldWideView Rust data-source package for `arcgis.7e858cd8a5b3.l0`.

ArcGIS FeatureServer layer 'Airport Overlay Zones' from 'AirportOverlayService'. Airport overlay zones for the Morgan County Airport.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7e858cd8a5b34bd3b77de972b4ce2de9
- Service: https://services5.arcgis.com/9zdKz4c9IFXMrlCe/arcgis/rest/services/AirportOverlayService/FeatureServer
- Layer: `Airport Overlay Zones` (`esriGeometryPolygon`)
- Owner: `MCPlanningTwo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
