# Fish Stocking Data For Recreational Purposes

WorldWideView Rust data-source package for `arcgis.c725d683af73.l0`.

ArcGIS FeatureServer layer 'FishStockingDataForRecreationalPurposes' from 'Fish Stocking Data For Recreational Purposes'. This data is a subset of fish stocking data by the Ministry of Natural Resources and Forestry.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c725d683af734e6da7850fe0f0b73eb3
- Service: https://services1.arcgis.com/TJH5KDher0W13Kgo/arcgis/rest/services/FishStockingDataForRecreationalPurposes/FeatureServer
- Layer: `FishStockingDataForRecreationalPurposes` (`esriGeometryPoint`)
- Owner: `adam.cottrill@ontario.ca_mnrf`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
