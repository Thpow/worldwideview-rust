# NWS Albuquerque - June 19th - 23rd Storm Reports — June Storm Reports

WorldWideView Rust data-source package for `arcgis.c739b65c7ac8.l0`.

ArcGIS FeatureServer layer 'June_StormReports' from 'NWS Albuquerque - June 19th - 23rd Storm Reports'. Storm reports collect from the National Weather Service's StormData datbase highlighting severe weather and flash flooding impacts across northern and central NM from June 19th - 23rd. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c739b65c7ac84652bb0c740132dda98a
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/June_StormReports/FeatureServer
- Layer: `June_StormReports` (`esriGeometryPoint`)
- Owner: `NWS.ABQ_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
