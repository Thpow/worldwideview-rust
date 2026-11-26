# RIV Riparian Buffers — RIV Riparian Buffer

WorldWideView Rust data-source package for `arcgis.c64ce321fc38.l0`.

ArcGIS FeatureServer layer 'RIV_Riparian_Buffer' from 'RIV_Riparian_Buffers'. Riverfront Zoning Riparian Buffers, 125 feet

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c64ce321fc384d7989b8fe467dfb7792
- Service: https://services1.arcgis.com/YZCmUqbcsUpOKfj7/arcgis/rest/services/RIV_Riparian_Buffers/FeatureServer
- Layer: `RIV_Riparian_Buffer` (`esriGeometryPolygon`)
- Owner: `pgh.admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
