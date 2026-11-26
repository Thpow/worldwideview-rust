# RTD System For EOC — Bus Stop

WorldWideView Rust data-source package for `arcgis.8902019e69fa.l1`.

ArcGIS FeatureServer layer 'Bus Stop' from 'RTD System For EOC'. GIS Map including all boundary and system layers for current and future runboards. This layer was designed to be used in the RTD Police Sector web map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8902019e69fa46499d15b346ca716759
- Service: https://services5.arcgis.com/1fZoXlzLW6FCIUcE/arcgis/rest/services/RTD_System_For_EOC/FeatureServer
- Layer: `Bus Stop` (`esriGeometryPoint`)
- Owner: `Daniel_Eisenberg_rtd_denver`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
