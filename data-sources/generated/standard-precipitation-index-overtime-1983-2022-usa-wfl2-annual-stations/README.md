# annual stations (IDM802110083 ohiostate)

WorldWideView Rust data-source package for `arcgis.dfe0b82e8ee1.l0`.

ArcGIS FeatureServer layer 'annual_stations' from 'Standard Precipitation Index Overtime_ 1983 _ 2022_ USA_WFL2'. The Standard Precipitation Index (SPI) average from SPI values between 1983 and 2022. Data sourced from the North American Drought Monitor.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dfe0b82e8ee148b68c62bc14ebcf32ff
- Service: https://services6.arcgis.com/tuxY7TQIaDhLWARO/arcgis/rest/services/Standard_Precipitation_Index_Overtime__1983___2022__USA_WFL2/FeatureServer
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
