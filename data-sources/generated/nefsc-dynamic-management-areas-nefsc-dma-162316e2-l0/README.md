# NEFSC Dynamic Management Areas — NEFSC DMA

WorldWideView Rust data-source package for `arcgis.162316e221d5.l0`.

ArcGIS FeatureServer layer 'NEFSC_DMA' from 'NEFSC_Dynamic_Management_Areas'. The DMA API Layer layer displays all currently active Right Whale Dynamic Management Areas (DMAs) and Right Whale Slow Zones (Slow Zones). Slow Zones and DMAs are part of a voluntary program that NOAA Fisheries uses to notify vessel operators to slow down to avoid right whales. NOAA Fisheries establishes DMAs based on visual sightings of three or m

- ArcGIS item: https://www.arcgis.com/home/item.html?id=162316e221d544e195be8cedd89e5c5b
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/NEFSC_Dynamic_Management_Areas/FeatureServer
- Layer: `NEFSC_DMA` (`esriGeometryPolygon`)
- Owner: `nmfs.nefsc_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
