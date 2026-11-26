# Daily mean wind speed in Hong Kong — WSPD

WorldWideView Rust data-source package for `arcgis.c19f792334bd.l0`.

ArcGIS FeatureServer layer 'WSPD' from 'Daily mean wind speed in Hong Kong'. This layer shows Daily mean wind speed in Hong Kong.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c19f792334bd480ea7eef2c43cc313a5
- Service: https://services3.arcgis.com/6j1KwZfY2fZrfNMR/arcgis/rest/services/Daily_mean_wind_speed_in_Hong_Kong/FeatureServer
- Layer: `WSPD` (`esriGeometryPoint`)
- Owner: `esrichinahk`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
