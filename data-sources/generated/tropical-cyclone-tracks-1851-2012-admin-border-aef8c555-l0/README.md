# Admin Border (ncei cds noaa)

WorldWideView Rust data-source package for `arcgis.aef8c555d682.l0`.

ArcGIS FeatureServer layer 'Admin Border' from 'Tropical Cyclone Tracks 1851-2012'. Paths of tropical cyclones from 1851 to 2012.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aef8c555d6824245b492323216aeb883
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Tropical_Cyclone_Tracks_in_the_Gulf_of_Mexico/FeatureServer
- Layer: `Admin Border` (`esriGeometryPolyline`)
- Owner: `ncei_cds_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
