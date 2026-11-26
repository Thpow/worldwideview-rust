# WRAST Drought Monitor — Military Installations

WorldWideView Rust data-source package for `arcgis.f56cef229b20.l0`.

ArcGIS FeatureServer layer 'Military Installations' from 'WRAST Drought Monitor_WFL1'. Drought Monitor 2000-2020

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f56cef229b2046a79deaa8c81ca384ba
- Service: https://services1.arcgis.com/CDe8d2aaeFz4FBy6/arcgis/rest/services/WRAST_Drought_Monitor_WFL1/FeatureServer
- Layer: `Military Installations` (`esriGeometryPolygon`)
- Owner: `NMSU_SparcLab`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
