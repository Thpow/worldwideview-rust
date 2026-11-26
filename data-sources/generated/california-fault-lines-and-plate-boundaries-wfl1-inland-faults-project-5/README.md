# California Fault Lines and Plate Boundaries — Inland Faults Project

WorldWideView Rust data-source package for `arcgis.556079a64708.l4`.

ArcGIS FeatureServer layer 'Inland_Faults_Project' from 'California Fault Lines and Plate Boundaries_WFL1'. This is a map of Los Angeles California's fault lines and active fault lines. I have also included where each weather station is located so people can stay on top of fault lines.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=556079a647084ee1b07c68daa5eaeb89
- Service: https://services1.arcgis.com/ZIL9uO234SBBPGL7/arcgis/rest/services/California_Fault_Lines_and_Plate_Boundaries_WFL1/FeatureServer
- Layer: `Inland_Faults_Project` (`esriGeometryPolyline`)
- Owner: `ppenna_USCSSI`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
