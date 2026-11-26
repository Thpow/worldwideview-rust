# AllAccessSites: AllAccessSites

WorldWideView Rust data-source package for `arcgis.107870867c54.l0`.

ArcGIS FeatureServer layer 'AllAccessSites' from 'AllAccessSites'. This feature class contains boat launch and marina sites. Use this data set when you want to show boat RAMPS. This data set is to be used in conjuction with the fishing sites data set when you want to show places to fish.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=107870867c544c93a51d33ed69436f7b
- Service: https://services3.arcgis.com/PWXNAH2YKmZY7lBq/arcgis/rest/services/AllAccessSites/FeatureServer
- Layer: `AllAccessSites` (`esriGeometryPoint`)
- Owner: `TWRA_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
