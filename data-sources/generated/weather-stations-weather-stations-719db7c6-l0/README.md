# Weather Stations (dlkocis)

WorldWideView Rust data-source package for `arcgis.719db7c617f6.l0`.

ArcGIS FeatureServer layer 'Weather_Stations' from 'Weather_Stations'. Weather station points along the Boston Marathon route

- ArcGIS item: https://www.arcgis.com/home/item.html?id=719db7c617f647bbb60a4dc94ab07e3d
- Service: https://services1.arcgis.com/TXaY625xGc0yvAuQ/arcgis/rest/services/Weather_Stations/FeatureServer
- Layer: `Weather_Stations` (`esriGeometryPoint`)
- Owner: `dlkocis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
