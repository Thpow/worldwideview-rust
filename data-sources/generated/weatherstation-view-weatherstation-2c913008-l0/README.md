# Weather Station View — Weather Station

WorldWideView Rust data-source package for `arcgis.2c913008e352.l0`.

ArcGIS FeatureServer layer 'WeatherStation' from 'WeatherStation_View'. SDG&E Weather Stations

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2c913008e3524a8095f4bf06b203d59d
- Service: https://services.arcgis.com/S0EUI1eVapjRPS5e/arcgis/rest/services/WeatherStation_View/FeatureServer
- Layer: `WeatherStation` (`esriGeometryPoint`)
- Owner: `EGIS_SDGE_PORTAL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
