# Glacier Bay Alaska Vector Data Update — GBNPP AOI Random Points

WorldWideView Rust data-source package for `arcgis.8005835ce8da.l13`.

ArcGIS FeatureServer layer 'GBNPP_AOI_RandomPoints' from 'Glacier Bay Alaska Vector Data Update_WFL1'. This map contains vector data for use in the EMR and satellite project for glaciers and sea ice. The map contains layers for random points, an area of interest polygon, and various hexagon tessellations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8005835ce8da400c8a30798ded30342c
- Service: https://services4.arcgis.com/QdHwhlbx61LR3TWb/arcgis/rest/services/Glacier_Bay_Alaska_Vector_Data_Update_WFL1/FeatureServer
- Layer: `GBNPP_AOI_RandomPoints` (`esriGeometryPoint`)
- Owner: `tga_admin01`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
