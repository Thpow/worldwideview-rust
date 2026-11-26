# Coral Bleaching Heat Stress — Stations

WorldWideView Rust data-source package for `arcgis.69d0acc52982.l0`.

ArcGIS FeatureServer layer 'Stations' from 'Coral Bleaching Heat Stress'. NOAA's Coral Reef Watch program monitors coral bleaching conditions around the world. This data updates daily, so you can explore current conditions.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=69d0acc529824b37b245e52e6dbeb7b5
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Coral_Reef_Stations/FeatureServer
- Layer: `Stations` (`esriGeometryPoint`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
