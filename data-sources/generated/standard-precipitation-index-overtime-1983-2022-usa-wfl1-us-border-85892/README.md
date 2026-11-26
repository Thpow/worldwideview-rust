# us border

WorldWideView Rust data-source package for `arcgis.85892fc3c46e.l0`.

ArcGIS FeatureServer layer 'us_border' from 'Standard Precipitation Index Overtime_ 1983 _ 2022_ USA_WFL1'. The Standard Precipitation Index (SPI) average from SPI values between 1983 and 2022. Data sourced from the North American Drought Monitor.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=85892fc3c46e4f3a85d89a3dd4f709c2
- Service: https://services6.arcgis.com/tuxY7TQIaDhLWARO/arcgis/rest/services/Standard_Precipitation_Index_Overtime__1983___2022__USA_WFL1/FeatureServer
- Layer: `us_border` (`esriGeometryPolygon`)
- Owner: `IDM802110083_ohiostate`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
