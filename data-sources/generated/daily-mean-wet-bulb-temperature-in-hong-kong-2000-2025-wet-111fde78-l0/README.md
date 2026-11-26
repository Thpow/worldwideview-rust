# WET

WorldWideView Rust data-source package for `arcgis.111fde78e771.l0`.

ArcGIS FeatureServer layer 'WET' from 'Daily mean wet bulb temperature in Hong Kong (2000-2025)'. This layer shows the records of daily mean wet bulb temperature in Hong Kong. It is a set of data made available by the Hong Kong Observatory (Item updated: 19 May, 2026).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=111fde78e771472f9b605107f20cb8d3
- Service: https://services3.arcgis.com/6j1KwZfY2fZrfNMR/arcgis/rest/services/Daily_mean_wet_bulb_temperature_in_Hong_Kong/FeatureServer
- Layer: `WET` (`esriGeometryPoint`)
- Owner: `esrichinahk`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
