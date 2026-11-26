# Fiber Progress view — Distribution Area

WorldWideView Rust data-source package for `arcgis.ff9242d7d100.l0`.

ArcGIS FeatureServer layer 'Distribution Area' from 'FiberProgress_view'. This map displays areas that are currently open for sirvice in green, areas that are soon the be open in yellow, and areas that are to be open later this year 2023/begining of next year 2024.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ff9242d7d10047d8b4de130c4991fc4e
- Service: https://services7.arcgis.com/kY8JFNt2NP4Zmqyg/arcgis/rest/services/FiberProgress_view/FeatureServer
- Layer: `Distribution Area` (`esriGeometryPolygon`)
- Owner: `blovett_jwemc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
