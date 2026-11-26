# Severe Weather April2020 — SGA April Tornadoes

WorldWideView Rust data-source package for `arcgis.c90d21b0df97.l0`.

ArcGIS FeatureServer layer 'SGA_AprilTornadoes' from 'SevereWeather_April2020'. Severe weather events in the SGRC region April 2020

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c90d21b0df97457a8984e84ecad79f54
- Service: https://services3.arcgis.com/fYt1jp3hqamxgSvI/arcgis/rest/services/SevereWeather_April2020/FeatureServer
- Layer: `SGA_AprilTornadoes` (`esriGeometryPoint`)
- Owner: `sgrcgis_valor1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
