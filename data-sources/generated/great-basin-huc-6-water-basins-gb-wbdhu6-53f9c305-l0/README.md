# Great Basin HUC 6 Water Basins — GB Wbdhu6

WorldWideView Rust data-source package for `arcgis.53f9c3055ec9.l0`.

ArcGIS FeatureServer layer 'GB_WBDHU6' from 'Great Basin HUC 6 Water Basins'. The intent of defining Hydrologic Units (HU) within the Watershed Boundary Dataset is to establish a base-line drainage boundary framework, accounting for all land and surface areas. Hydrologic units are intended to be used as a tool for water-resource management and planning activities particularly for site-specific and localized studies requiring

- ArcGIS item: https://www.arcgis.com/home/item.html?id=53f9c3055ec9452fb6cb23356967a603
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/GB_WBDHU6/FeatureServer
- Layer: `GB_WBDHU6` (`esriGeometryPolygon`)
- Owner: `NWS.CYS_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
