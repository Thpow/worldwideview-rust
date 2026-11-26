# Global Yearly Temperature Anomaly (1850 - present) — Yearly Temperature Anomaly

WorldWideView Rust data-source package for `arcgis.861938b2dd37.l0`.

ArcGIS FeatureServer layer 'Yearly Temperature Anomaly' from 'Global Yearly Temperature Anomaly (1850 - present)'. Climate analysis of global mean air and ocean temperature for each year compared to the 1971-2000 average provided by NOAA’s National Centers for Environmental Information. (Mature Support)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=861938b2dd3747789c144350048a838c
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NOAA_temp_yearly_historic/FeatureServer
- Layer: `Yearly Temperature Anomaly` (`esriGeometryPoint`)
- Owner: `esri_livefeeds2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
