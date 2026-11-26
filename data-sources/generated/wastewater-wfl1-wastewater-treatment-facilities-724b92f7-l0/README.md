# Wastewater — Wastewater Treatment Facilities

WorldWideView Rust data-source package for `arcgis.724b92f78ba9.l0`.

ArcGIS FeatureServer layer 'Wastewater Treatment Facilities' from 'Wastewater_WFL1'. Map of California showing wastewater treatment plant locations, electric grid information, air quality, disadvantaged communities, and opportunity zones. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=724b92f78ba94d0692b31a673cc64d39
- Service: https://services5.arcgis.com/OCY4MgI6bGqUzBPm/arcgis/rest/services/Wastewater_WFL1/FeatureServer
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
