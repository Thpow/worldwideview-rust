# Bus Stops: Bus Stops

WorldWideView Rust data-source package for `arcgis.29de9d04a345.l0`.

ArcGIS FeatureServer layer 'Bus Stops' from 'Bus Stops'. Point representation of bus stop locations which occur along roadways, terminals and park and ride facilities.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=29de9d04a3454e11a1e0a1f78a27bc07
- Service: https://services2.arcgis.com/11XBiaBYA9Ep0yNJ/arcgis/rest/services/Bus_Stops_2/FeatureServer
- Layer: `Bus Stops` (`esriGeometryPoint`)
- Owner: `opendata_HRM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
