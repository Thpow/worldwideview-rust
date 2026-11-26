# Global Monthly Temperature Anomaly (Latest) — Monthly Temperature Anomaly

WorldWideView Rust data-source package for `arcgis.800c0f5aed3b.l0`.

ArcGIS FeatureServer layer 'Monthly Temperature Anomaly' from 'Global Monthly Temperature Anomaly (Latest)'. Climate analysis of global air and ocean temperature compared to the 1971-2000 average provided by NOAA’s National Centers for Environmental Information. The most recent monthly analysis is shown. (Mature Support)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=800c0f5aed3b48d493477a428ac1e747
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NOAA_temp_latest/FeatureServer
- Layer: `Monthly Temperature Anomaly` (`esriGeometryPoint`)
- Owner: `esri_livefeeds2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
