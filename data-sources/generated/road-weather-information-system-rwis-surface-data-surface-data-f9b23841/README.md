# Road Weather Information System (RWIS) - Surface Data: Surface Data

WorldWideView Rust data-source package for `arcgis.f9b238416264.l0`.

ArcGIS FeatureServer layer 'Surface Data' from 'Road Weather Information System (RWIS) - Surface Data'. Live Surface Data from the Roadway Weather Information System (RWIS) Data for Iowa.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f9b2384162644ca5960259d1012cdded
- Service: https://services.arcgis.com/8lRhdTsQyJpO52F1/arcgis/rest/services/RWIS_Surface_Data_View/FeatureServer
- Layer: `Surface Data` (`esriGeometryPoint`)
- Owner: `IowaDOT_SODA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
