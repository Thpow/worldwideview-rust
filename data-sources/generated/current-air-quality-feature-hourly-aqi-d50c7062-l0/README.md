# Current Air Quality Feature — Hourly AQI

WorldWideView Rust data-source package for `arcgis.d50c7062e902.l0`.

ArcGIS FeatureServer layer 'Hourly AQI' from 'Current Air Quality Feature'. Current Air Quality Feature. Color-coded map of current air quality updated hourly with data from each monitoring station.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d50c7062e9024c68b22bd4f15710a7f6
- Service: https://services2.arcgis.com/I4NVzmfP3kyPvlVg/arcgis/rest/services/HourlyAQI_prod/FeatureServer
- Layer: `Hourly AQI` (`esriGeometryPolygon`)
- Owner: `jliaqmd`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
