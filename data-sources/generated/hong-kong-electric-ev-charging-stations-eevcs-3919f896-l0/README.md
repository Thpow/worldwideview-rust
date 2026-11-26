# Hong Kong Electric EV Charging Stations — EEVCS

WorldWideView Rust data-source package for `arcgis.3919f89612a3.l0`.

ArcGIS FeatureServer layer 'EEVCS' from 'Hong Kong Electric EV Charging Stations'. This layer shows the location of Hong Kong Electric EV Charging stations. It is a set of data made available by the Hongkong Electric Company

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3919f89612a34a7db9d9428c450e7d66
- Service: https://services3.arcgis.com/6j1KwZfY2fZrfNMR/arcgis/rest/services/HK_Electric_EV_charging_stations_in_Hong_Kong/FeatureServer
- Layer: `EEVCS` (`esriGeometryPoint`)
- Owner: `esrichinahk`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
