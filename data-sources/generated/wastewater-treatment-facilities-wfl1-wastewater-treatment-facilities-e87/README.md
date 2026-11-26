# Wastewater Treatment Facilities

WorldWideView Rust data-source package for `arcgis.e87cdf6fa179.l0`.

ArcGIS FeatureServer layer 'Wastewater Treatment Facilities' from 'Wastewater Treatment Facilities_WFL1'. Map of wastewater treatment facilities in California, along with air quality, electric grid, and vulnerable areas layers

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e87cdf6fa17945e9a6f427669f47b772
- Service: https://services5.arcgis.com/OCY4MgI6bGqUzBPm/arcgis/rest/services/Wastewater_Treatment_Facilities_WFL1/FeatureServer
- Layer: `Wastewater Treatment Facilities` (`esriGeometryPoint`)
- Owner: `Antonia.Franco@aecom.com_aecom`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
