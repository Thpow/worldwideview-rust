# DEW

WorldWideView Rust data-source package for `arcgis.3be98bd8342c.l0`.

ArcGIS FeatureServer layer 'DEW' from 'Daily mean dew point temperature in Hong Kong (2010-2026)'. This layer shows the records of daily mean dew point temperature in Hong Kong (2010-2026). It is a set of data made available by the Hong Kong Observatory (Item updated: 19 May, 2026).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3be98bd8342c493ea36b6cc8add732e0
- Service: https://services3.arcgis.com/6j1KwZfY2fZrfNMR/arcgis/rest/services/Dailyvmeanvdewvpointvtemperature_in_Hong_Kong/FeatureServer
- Layer: `DEW` (`esriGeometryPoint`)
- Owner: `esrichinahk`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
