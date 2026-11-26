# Glacier Bay Alaska Vector Data — Glacier Bay National Park And Preserve

WorldWideView Rust data-source package for `arcgis.afd56b359625.l0`.

ArcGIS FeatureServer layer 'GlacierBayNationalParkAndPreserve' from 'Glacier Bay Alaska Vector Data_WFL1'. This map contains vector data for the area around Glacier Bay National Preserve used for a remote sensing and data analysis project.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=afd56b3596254b2a8d3df4b04602c050
- Service: https://services4.arcgis.com/QdHwhlbx61LR3TWb/arcgis/rest/services/Glacier_Bay_Alaska_Vector_Data_WFL1/FeatureServer
- Layer: `GlacierBayNationalParkAndPreserve` (`esriGeometryPolygon`)
- Owner: `tga_admin01`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
