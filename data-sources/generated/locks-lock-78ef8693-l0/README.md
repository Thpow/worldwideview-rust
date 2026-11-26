# Locks — Lock

WorldWideView Rust data-source package for `arcgis.78ef8693f30b.l0`.

ArcGIS FeatureServer layer 'Lock' from 'Locks'. The Navigation Data Center (NDC) provides information on locks through the Lock Performance Monitoring System (LPMS), which is a web-based system used to collect and report data on vessels that traverse through Corps-owned or operated locks in near real-time. The primary purpose of the LPMS is to capture data relating to operations of locks, which 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=78ef8693f30b40b980737c561ce6b103
- Service: https://services7.arcgis.com/n1YM8pTrFmm7L4hs/arcgis/rest/services/Locks/FeatureServer
- Layer: `Lock` (`esriGeometryPoint`)
- Owner: `usace_iwr_cac`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
