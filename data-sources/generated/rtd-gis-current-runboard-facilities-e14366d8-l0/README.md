# RTD GIS Current Runboard — Facilities

WorldWideView Rust data-source package for `arcgis.e14366d81064.l0`.

ArcGIS FeatureServer layer 'Facilities' from 'RTD_GIS_Current_Runboard'. RTD's data for ArcGIS online resources.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e14366d810644a3c95a4f3770799bd54
- Service: https://services5.arcgis.com/1fZoXlzLW6FCIUcE/arcgis/rest/services/RTD_GIS_Current_Runboard/FeatureServer
- Layer: `Facilities` (`esriGeometryPoint`)
- Owner: `rtdgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
