# MCTX Live Cameras — Traffic Camera

WorldWideView Rust data-source package for `arcgis.bb2aa4253986.l0`.

ArcGIS FeatureServer layer 'Traffic Camera' from 'MCTX Live Cameras'. Locations of traffic cameras in Commissioner Precinct 3. View Used for the MCTX Live App

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bb2aa42539864062b55011c67510cfe2
- Service: https://services1.arcgis.com/PRoAPGnMSUqvTrzq/arcgis/rest/services/MCTX_Live_Cameras/FeatureServer
- Layer: `Traffic Camera` (`esriGeometryPoint`)
- Owner: `GIS.Data_MOCO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
