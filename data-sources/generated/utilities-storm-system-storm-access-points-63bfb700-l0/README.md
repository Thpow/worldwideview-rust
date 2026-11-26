# Utilities Storm System — Storm Access Points

WorldWideView Rust data-source package for `arcgis.63bfb7005fce.l0`.

ArcGIS FeatureServer layer 'Storm Access Points' from 'Utilities Storm System'. Storm drainage infrastructure locations within the Bellevue service area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=63bfb7005fce4ecd84daf9df5da17a55
- Service: https://services1.arcgis.com/EYzEZbDhXZjURPbP/arcgis/rest/services/Utilities_Storm_Sewer_System/FeatureServer
- Layer: `Storm Access Points` (`esriGeometryPoint`)
- Owner: `gisdba_cobgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
