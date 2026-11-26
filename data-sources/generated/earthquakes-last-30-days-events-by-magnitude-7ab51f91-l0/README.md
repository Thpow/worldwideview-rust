# Earthquakes (Last 30 Days) — Events by Magnitude

WorldWideView Rust data-source package for `arcgis.7ab51f91c537.l0`.

ArcGIS FeatureServer layer 'Events by Magnitude' from 'Earthquakes (Last 30 Days)'. Explore the earthquakes occurring in the last 30 days and the extent of their shaking with this map layer.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7ab51f91c53744499e953db503805e50
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/USGS_Seismic_Data_v1/FeatureServer
- Layer: `Events by Magnitude` (`esriGeometryPoint`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
