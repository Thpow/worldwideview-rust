# USA Satellite 5-Day Flood Extent (VIIRS/ABI) — Joint Viirsabi 5 Day Composite Flood Extent

WorldWideView Rust data-source package for `arcgis.65960a09d926.l0`.

ArcGIS FeatureServer layer 'JointVIIRSABI_5DayCompositeFloodExtent' from 'USA Satellite 5-Day Flood Extent (VIIRS/ABI)'. Composite flood extent based on Joint VIIRS/ABI Floodwater Fraction data showing areas likely impacted by flooding.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=65960a09d926460aa8f827272f791aab
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/Joint_VIIRS_ABI_Five_Day_Satellite_Flood_Extent/FeatureServer
- Layer: `JointVIIRSABI_5DayCompositeFloodExtent` (`esriGeometryPolygon`)
- Owner: `FEMA_MAC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
