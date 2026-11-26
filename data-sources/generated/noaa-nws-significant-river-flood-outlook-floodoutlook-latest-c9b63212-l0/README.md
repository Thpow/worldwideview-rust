# NOAA NWS Significant River Flood Outlook — Floodoutlook Latest

WorldWideView Rust data-source package for `arcgis.c9b63212d2e5.l0`.

ArcGIS FeatureServer layer 'FLOODOUTLOOK_LATEST' from 'NOAA NWS Significant River Flood Outlook'. This real-time river flood hazard data is a component for the CRWU Navigator for Emergency Planning/Response.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c9b63212d2e54b56867f6f1f6e0b801f
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/FLOODOUTLOOK_LATEST/FeatureServer
- Layer: `FLOODOUTLOOK_LATEST` (`esriGeometryPolygon`)
- Owner: `ggray_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
