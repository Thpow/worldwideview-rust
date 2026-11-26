# Netatmo Weather Station — Netatmo stations yearly

WorldWideView Rust data-source package for `arcgis.fbc58b86cc35.l0`.

ArcGIS FeatureServer layer 'Netatmo_stations_yearly' from 'Netatmo Weather Station'. Netatmo weather stations used for the UHI interpolation

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fbc58b86cc35438f9c129a243b37b1d8
- Service: https://services1.arcgis.com/Rb9MKKyDOX5VLHwq/arcgis/rest/services/Netatmo_Weather_Station/FeatureServer
- Layer: `Netatmo_stations_yearly` (`esriGeometryPoint`)
- Owner: `arend036_WUR_GIRS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
