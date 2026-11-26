# Tornado Data1970 — Mile Markers

WorldWideView Rust data-source package for `arcgis.7c6d56b62089.l0`.

ArcGIS FeatureServer layer 'Mile Markers' from 'TornadoData1970'. The is the data to run the 1970 Lubbock Tornado Anniversary Story Map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7c6d56b6208945918a75696d7ab9d329
- Service: https://services2.arcgis.com/eYXun6c1pgy8Qpta/arcgis/rest/services/TornadoData1970/FeatureServer
- Layer: `Mile Markers` (`esriGeometryPoint`)
- Owner: `THudson_CityofLubbock`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
