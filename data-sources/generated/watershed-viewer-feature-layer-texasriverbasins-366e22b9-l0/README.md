# Watershed Viewer Feature Layer: TexasRiverBasins

WorldWideView Rust data-source package for `arcgis.366e22b9b87e.l0`.

ArcGIS FeatureServer layer 'TexasRiverBasins' from 'Watershed Viewer Feature Layer'. The Texas Watershed Viewer allows users to identify local watersheds, sub watersheds, river basins, and river sub basins throughout the State of Texas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=366e22b9b87e4fd6aa957c39dcfd1ae7
- Service: https://services1.arcgis.com/1mtXwieMId59thmg/arcgis/rest/services/WatershedViewerData/FeatureServer
- Layer: `TexasRiverBasins` (`esriGeometryPolygon`)
- Owner: `TPWD_IT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
