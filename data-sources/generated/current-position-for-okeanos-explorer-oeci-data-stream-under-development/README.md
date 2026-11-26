# Current Position for Okeanos Explorer (OECI data stream - under development) — EX udp position

WorldWideView Rust data-source package for `arcgis.5e1dd88c5fe9.l0`.

ArcGIS FeatureServer layer 'EX_udp_position' from 'Current Position for Okeanos Explorer (OECI data stream - under development)'. This feature layer provides near-real-time information of NOAA Ship Okeanos Explorer’s location and meteorological readings (5 minute update interval).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5e1dd88c5fe9416295d4564ca3387ec7
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/current_okeanos_explorer_position/FeatureServer
- Layer: `EX_udp_position` (`esriGeometryPoint`)
- Owner: `ncei_oer_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
