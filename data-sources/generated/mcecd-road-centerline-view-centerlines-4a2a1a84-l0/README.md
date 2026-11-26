# MCECD Road Centerline View — Centerlines

WorldWideView Rust data-source package for `arcgis.4a2a1a84c710.l0`.

ArcGIS FeatureServer layer 'Centerlines' from 'MCECD Road Centerline View'. This dataset view provides road centerline information within Montgomery County, sourced from the Montgomery County Emergency Communication District and provided to the Montgomery County GIS. Road centerlines represent the geometric centerlines of roadways and are essential for navigation, emergency response planning, and spatial analysis.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4a2a1a84c710407497ce5e3d7cfab958
- Service: https://services1.arcgis.com/PRoAPGnMSUqvTrzq/arcgis/rest/services/Road_Centerline_View/FeatureServer
- Layer: `Centerlines` (`esriGeometryPolyline`)
- Owner: `GIS.Data_MOCO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
