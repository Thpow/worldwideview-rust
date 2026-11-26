# Offshore Structures Inventory - Public — Off Shore Inventory

WorldWideView Rust data-source package for `arcgis.551eb385d01c.l0`.

ArcGIS FeatureServer layer 'OffShoreInventory' from 'Offshore Structures Inventory - Public'. Updated: 6/14/2018. Oil and gas platforms or wells that are above the waterline, located in GLO-managed waters (bays or the Gulf of America). Data includes, location, type, and GLO site number.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=551eb385d01c422abc27394405e1bd3f
- Service: https://services1.arcgis.com/YWG34dhJxrbxQWdF/arcgis/rest/services/OffshoreInventoryPublic/FeatureServer
- Layer: `OffShoreInventory` (`esriGeometryPoint`)
- Owner: `TxGLOGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
