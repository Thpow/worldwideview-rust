# Bocas Bathymetry Map — 5m Bath

WorldWideView Rust data-source package for `arcgis.b8b05812433f.l1`.

ArcGIS FeatureServer layer '5m Bath' from 'Bocas Bathymetry Map_WFL1'. Lisa Addington produced this GIS database for the Bocas del Toro Province. The project was funded by Smithsonian Tropical Research Institute. If you use this map in a publication we would appreciate it if you would mention it in the acknowledgement

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b8b05812433f45aca444f7887b68f92f
- Service: https://services2.arcgis.com/HRY6x8qt5qjGnAA9/arcgis/rest/services/Bocas_Bathymetry_Map_WFL1/FeatureServer
- Layer: `5m Bath` (`esriGeometryPolyline`)
- Owner: `mjss25`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
