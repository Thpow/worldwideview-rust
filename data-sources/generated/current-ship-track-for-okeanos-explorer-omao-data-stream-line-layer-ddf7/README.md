# Current Ship Track for Okeanos Explorer (OMAO data stream) — Line layer

WorldWideView Rust data-source package for `arcgis.ddf7263ea761.l0`.

ArcGIS FeatureServer layer 'Line layer' from 'Current Ship Track for Okeanos Explorer (OMAO data stream)'. This feature layer provides the ship track for NOAA Ship Okeanos Explorer’s current expedition (10 minute update interval).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ddf7263ea7614932a24f2ce16a0557d5
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Okeanos_Trackline/FeatureServer
- Layer: `Line layer` (`esriGeometryPolyline`)
- Owner: `ncei_oer_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
