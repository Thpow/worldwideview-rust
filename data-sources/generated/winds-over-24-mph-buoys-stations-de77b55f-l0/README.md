# Winds (Over 24 mph) - Buoys — Stations

WorldWideView Rust data-source package for `arcgis.de77b55f5c0c.l0`.

ArcGIS FeatureServer layer 'Stations' from 'Winds (Over 24 mph) - Buoys'. Winds (Over 24 mph) and Weather Conditions

- ArcGIS item: https://www.arcgis.com/home/item.html?id=de77b55f5c0c417f8a5b72e2489bd54e
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NOAA_METAR_current_wind_speed_direction_v1/FeatureServer
- Layer: `Stations` (`esriGeometryPoint`)
- Owner: `marshall.stevenson1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
