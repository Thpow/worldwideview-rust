# Imagery Warehouse - 2007 Ortho Grid (Hosted) — Grid 2007 ortho

WorldWideView Rust data-source package for `arcgis.0b3ef25b14e2.l0`.

ArcGIS FeatureServer layer 'Grid_2007_ortho' from 'Imagery Warehouse - 2007 Ortho Grid (Hosted)'. These polygons were developed to define the overall extent of the imagery to be produced, and to assist users in locating the particular image file(s) of interest to them. Attributes have been added to enable individual orthophoto tile downloads of various vintages from the NJGIN Imagery Warehouse or directly from the user's desktop GIS.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0b3ef25b14e24931b5f4b0168aeb5ddd
- Service: https://services2.arcgis.com/XVOqAjTOJ5P6ngMu/arcgis/rest/services/grid2007d/FeatureServer
- Layer: `Grid_2007_ortho` (`esriGeometryPolygon`)
- Owner: `NJOGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
