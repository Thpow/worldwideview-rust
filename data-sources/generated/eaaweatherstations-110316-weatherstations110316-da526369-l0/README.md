# EAA Weather Stations 110316

WorldWideView Rust data-source package for `arcgis.da526369915d.l0`.

ArcGIS FeatureServer layer 'WeatherStations110316' from 'EAAWeatherStations_110316'. EAA Weather Stations with links to current weather data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=da526369915d4cb889a958639c945337
- Service: https://services2.arcgis.com/p0kPTvyvhLmiT5Ha/arcgis/rest/services/EAAWeatherStations_110316/FeatureServer
- Layer: `WeatherStations110316` (`esriGeometryPoint`)
- Owner: `SarahEasonEAA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
