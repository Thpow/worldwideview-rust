# Ski Conditions Joint NP

WorldWideView Rust data-source package for `arcgis.7bc7c6d3a699.l0`.

ArcGIS FeatureServer layer 'Ski_Conditions_Joint_NP' from 'Ski_Conditions_Joint_NP'. NORDIC PULSE PROD This layer is used to house the Gatineau Park Winter Trail data that is pushed to ArcGIS Online. Once online, the data will feed the GP ski, snowshoe, and snow-biking apps and maps. This data was created by copying required segments from the RPT layer and merging/splitting these segments based on the requirements from the client.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7bc7c6d3a6994f55a6f00a158ca1a826
- Service: https://services2.arcgis.com/WLyMuW006nKOfa5Z/arcgis/rest/services/Ski_Conditions_Joint_NP/FeatureServer
- Layer: `Ski_Conditions_Joint_NP` (`esriGeometryPolyline`)
- Owner: `NCC_CCN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
