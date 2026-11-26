# National Bridge Inventory: National Bridge Inventory

WorldWideView Rust data-source package for `arcgis.bd1b6ee96713.l0`.

ArcGIS FeatureServer layer 'National Bridge Inventory' from 'National Bridge Inventory'. Data in the NBI is used to meet legislative reporting requirements and provide bridge owners, the Federal Highway Administration (FHWA) and the general public with information on the number and condition of the Nation’s bridges.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bd1b6ee967134ea68fac351cef461b5e
- Service: https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/NTAD_National_Bridge_Inventory/FeatureServer
- Layer: `National Bridge Inventory` (`esriGeometryPoint`)
- Owner: `USDOT_BTS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
