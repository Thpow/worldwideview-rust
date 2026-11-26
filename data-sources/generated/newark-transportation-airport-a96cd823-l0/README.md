# Newark Transportation — Airport

WorldWideView Rust data-source package for `arcgis.a96cd823c7f2.l0`.

ArcGIS FeatureServer layer 'Airport' from 'Newark Transportation'. Group of Basic Transportation Layers for the City of Newark. Includes: Airport, Rail Stations, Rail Lines, Light Rail Stations, Light Rail Lines, Bus Stops, Bus Lines, and the Newark Area Road Network

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a96cd823c7f24d7690dede575fa25791
- Service: https://services1.arcgis.com/WAUuvHqqP3le2PMh/arcgis/rest/services/Newark_Transportation/FeatureServer
- Layer: `Airport` (`esriGeometryPoint`)
- Owner: `dikidjievai_newgin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
