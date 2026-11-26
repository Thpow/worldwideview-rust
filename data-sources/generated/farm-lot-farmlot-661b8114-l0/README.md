# Farm Lot

WorldWideView Rust data-source package for `arcgis.661b81141563.l0`.

ArcGIS FeatureServer layer 'FarmLot' from 'Farm Lot'. This data set consists of all the farmlots in both the US Military and the Virginia Military Survey Districts of Delaware County. This data set was created to facilitate in identifying all of the farmlots and their boundaries in both US Military and Virginia Military Survey Districts of Delaware County. This dataset is maintained on an as-needed ba

- ArcGIS item: https://www.arcgis.com/home/item.html?id=661b811415634a059c354fdfc4337ce6
- Service: https://services2.arcgis.com/ziXVKVy3BiopMCCU/arcgis/rest/services/Farm_Lot/FeatureServer
- Layer: `FarmLot` (`esriGeometryPolygon`)
- Owner: `delcoa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
