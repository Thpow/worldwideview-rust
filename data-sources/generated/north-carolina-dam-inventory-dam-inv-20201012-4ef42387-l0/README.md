# North Carolina Dam Inventory

WorldWideView Rust data-source package for `arcgis.4ef423879021.l0`.

ArcGIS FeatureServer layer 'dam_inv_20201012' from 'North Carolina Dam Inventory'. NCDEQ DEMLR Dam Safety, dam inventory with hazard classification and all details from IBEAM

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4ef4238790214334bd9261bcfa0e724a
- Service: https://services2.arcgis.com/kCu40SDxsCGcuUWO/arcgis/rest/services/dam_inv_20201012/FeatureServer
- Layer: `dam_inv_20201012` (`esriGeometryPoint`)
- Owner: `jasmith8_ncdenr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
