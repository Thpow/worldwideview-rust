# California Mineral Resources Data Portal Web Layers — Petition Reports

WorldWideView Rust data-source package for `arcgis.c4dde033ae0c.l0`.

ArcGIS FeatureServer layer 'Petition Reports' from 'California Mineral Resources Data Portal Web Layers'. Core feature layer containing all GIS data products produced by the California Geological Survey, Mineral Resources Program (MRP). This is a single location for updating data that will be displayed on the Department of Conservation, California Geological Survey website.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c4dde033ae0c419da14d07208d426ba4
- Service: https://gis.conservation.ca.gov/server/rest/services/CGS/IW_MineralResourcesProgram/FeatureServer
- Layer: `Petition Reports` (`esriGeometryPoint`)
- Owner: `gis_cadoc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
