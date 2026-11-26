# Pacific Northwest HUC 6 Water Basins

WorldWideView Rust data-source package for `arcgis.8d4a6ae8c518.l0`.

ArcGIS FeatureServer layer 'Pacific_Northwest_HUC_6_Water_Basins' from 'Pacific Northwest HUC 6 Water Basins'. The intent of defining Hydrologic Units (HU) within the Watershed Boundary Dataset is to establish a base-line drainage boundary framework, accounting for all land and surface areas. Hydrologic units are intended to be used as a tool for water-resource management and planning activities particularly for site-specific and localized studies requiring

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8d4a6ae8c51842088fb825fdb800e7f9
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Pacific_Northwest_HUC_6_Water_Basins/FeatureServer
- Layer: `Pacific_Northwest_HUC_6_Water_Basins` (`esriGeometryPolygon`)
- Owner: `NWS.CYS_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
