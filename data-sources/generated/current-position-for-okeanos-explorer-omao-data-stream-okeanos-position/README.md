# Current Position for Okeanos Explorer (OMAO data stream) — Okeanos Position

WorldWideView Rust data-source package for `arcgis.4bcb226ce9c4.l0`.

ArcGIS FeatureServer layer 'Okeanos Position' from 'Current Position for Okeanos Explorer (OMAO data stream)'. This feature layer provides near-real-time information of NOAA Ship Okeanos Explorer’s location and meteorological readings (10 minute update interval).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4bcb226ce9c446fc802cc7f5c29bcc5c
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Okeanos_Explorer_Position/FeatureServer
- Layer: `Okeanos Position` (`esriGeometryPoint`)
- Owner: `ncei_oer_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
