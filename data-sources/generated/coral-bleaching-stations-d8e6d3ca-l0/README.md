# Coral Bleaching — Stations

WorldWideView Rust data-source package for `arcgis.d8e6d3ca0de3.l0`.

ArcGIS FeatureServer layer 'Stations' from 'Coral Bleaching'. NOAA's Coral Reef Watch program monitors the coral bleaching conditions around the world. This data updates daily so you can explore current conditions.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d8e6d3ca0de34ab1833665d612dd87f3
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Coral_Reef_Stations/FeatureServer
- Layer: `Stations` (`esriGeometryPoint`)
- Owner: `sappleton_Education`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
