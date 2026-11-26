# Historical Fish Stocking Data

WorldWideView Rust data-source package for `arcgis.452c070f8218.l0`.

ArcGIS FeatureServer layer 'Historical_Fish_Stocking_Data' from 'Historical Fish Stocking Data'. This dataset is the most complete collection of historical fish stocking records available for the time period 1900 to 2015.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=452c070f82184edfbc813668e80a1255
- Service: https://services1.arcgis.com/TJH5KDher0W13Kgo/arcgis/rest/services/Historical_Fish_Stocking_Data/FeatureServer
- Layer: `Historical_Fish_Stocking_Data` (`esriGeometryPoint`)
- Owner: `adam.cottrill@ontario.ca_mnrf`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
