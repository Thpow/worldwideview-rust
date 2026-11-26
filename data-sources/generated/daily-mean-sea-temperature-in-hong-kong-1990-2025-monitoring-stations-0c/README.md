# Monitoring Stations

WorldWideView Rust data-source package for `arcgis.0c2d1c9a836f.l0`.

ArcGIS FeatureServer layer 'Monitoring Stations' from 'Daily mean sea temperature in Hong Kong (1990-2025)'. This layer shows the record of daily mean sea temperature in Hong Kong. It is a set of data made available by the Hong Kong Observatory (Item updated: 19 May, 2026).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0c2d1c9a836f41309ab8377c86088972
- Service: https://services3.arcgis.com/6j1KwZfY2fZrfNMR/arcgis/rest/services/Daily_mean_sea_temperature_in_Hong_Kong/FeatureServer
- Layer: `Monitoring Stations` (`esriGeometryPoint`)
- Owner: `esrichinahk`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
