# DEM Emergency Locations — DEM Evacuation Map Points

WorldWideView Rust data-source package for `arcgis.3afe76072708.l0`.

ArcGIS FeatureServer layer 'DEM Evacuation Map Points' from 'DEM Emergency Locations'. This layer contains emergency locations for County of Monterey active emergencies.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3afe76072708445cbc7df721895cd5f2
- Service: https://services2.arcgis.com/nOGTdfb4kF4dZljH/arcgis/rest/services/DEM_Emergency_Locations/FeatureServer
- Layer: `DEM Evacuation Map Points` (`esriGeometryPoint`)
- Owner: `GISAdmin_MontereyCo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
