# annual stations

WorldWideView Rust data-source package for `arcgis.b6847dfebfe3.l0`.

ArcGIS FeatureServer layer 'annual_stations' from 'North American Drought Monitor Stations_ SPI_ 1983 _ 2022_WFL1'. North American Drought Monitor (NADM) SPI values overtime.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b6847dfebfe34660983667d0d9f9c3a9
- Service: https://services6.arcgis.com/tuxY7TQIaDhLWARO/arcgis/rest/services/North_American_Drought_Monitor_Stations__SPI__1983___2022_WFL1/FeatureServer
- Layer: `annual_stations` (`esriGeometryPoint`)
- Owner: `IDM802110083_ohiostate`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
