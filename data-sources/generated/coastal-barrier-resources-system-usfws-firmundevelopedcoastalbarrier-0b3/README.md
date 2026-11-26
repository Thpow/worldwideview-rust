# Coastal Barrier Resources System (USFWS) — FIRM Undeveloped Coastal Barrier

WorldWideView Rust data-source package for `arcgis.0b3b4f6a58fb.l0`.

ArcGIS FeatureServer layer 'FIRMUndevelopedCoastalBarrier' from 'Coastal Barrier Resources System (USFWS)'. Coastal Barrier Resources System (CBRS) boundaries by US Fish and Wildlife Service. These boundaries were previously depicted on FEMA's Flood Insurance Map (FIRM) panels.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0b3b4f6a58fb4856af86c4696dc7fac5
- Service: https://services2.arcgis.com/LvWGAAhHwbCJ2GMP/arcgis/rest/services/FIRMUndevelopedCoastalBarrier/FeatureServer
- Layer: `FIRMUndevelopedCoastalBarrier` (`esriGeometryPolygon`)
- Owner: `LeeCountyFLGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
