# Transit Presto Stops — Bus Stops

WorldWideView Rust data-source package for `arcgis.105ec1a73f3a.l0`.

ArcGIS FeatureServer layer 'Bus_Stops' from 'Transit Presto Stops'. REQUIRED: A summary of the intentions with which the data set was developed.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=105ec1a73f3a447aaa526895f1458fc4
- Service: https://services5.arcgis.com/QJebCdoMf4PF8fJP/arcgis/rest/services/Bus_Stops/FeatureServer
- Layer: `Bus_Stops` (`esriGeometryPoint`)
- Owner: `frank.goehner@oakville.ca_ExploreOakville`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
