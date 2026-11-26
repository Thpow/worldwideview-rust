# MRNP Burn Scars — Main Range NP Shapefile

WorldWideView Rust data-source package for `arcgis.87bbc9711108.l0`.

ArcGIS FeatureServer layer 'Main_Range_NP_Shapefile' from 'MRNP_Burn_Scars'. MRNP_Burn_Scars detcted using Sentinel 2 imagery and the normalised burn ratio

- ArcGIS item: https://www.arcgis.com/home/item.html?id=87bbc971110847e3899293c8580ecac3
- Service: https://services1.arcgis.com/0BLakgVcDpWpuh4i/arcgis/rest/services/MRNP_Burn_Scars/FeatureServer
- Layer: `Main_Range_NP_Shapefile` (`esriGeometryPolygon`)
- Owner: `s4697669_UQmaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
