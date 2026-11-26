# Tustin Base Data — Site Address Points

WorldWideView Rust data-source package for `arcgis.e25eb3070310.l0`.

ArcGIS FeatureServer layer 'Site Address Points' from 'Tustin Base Data'. Tustin base data including address points, parcels, centerlines, zoning and more 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e25eb307031041fd9f8df1f681f16401
- Service: https://services8.arcgis.com/omhBSxytABi3T0US/arcgis/rest/services/Tustin_Base_Data/FeatureServer
- Layer: `Site Address Points` (`esriGeometryPoint`)
- Owner: `jromero_tustinca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
