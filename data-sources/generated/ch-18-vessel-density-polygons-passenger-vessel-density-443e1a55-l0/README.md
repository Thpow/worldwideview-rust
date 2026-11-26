# Ch 18 Vessel Density Polygons — Passenger Vessel Density

WorldWideView Rust data-source package for `arcgis.443e1a55a6af.l0`.

ArcGIS FeatureServer layer 'Passenger Vessel Density' from 'Ch 18 Vessel Density Polygons'.  National Marine Planning Framework, web service with the two polygon layers to provide pop-up attribute data for the passenger and cargo vessel tile layers in Chapter 18. Data provided by the Marine Institute, and may also incorporate data from other agencies and bodies.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=443e1a55a6af4efa827bc2bd2979478a
- Service: https://services-eu1.arcgis.com/jD89j6JX786MpRBU/arcgis/rest/services/Ch_18_Vessel_Density_Polygons/FeatureServer
- Layer: `Passenger Vessel Density` (`esriGeometryPolygon`)
- Owner: `marineplanningadmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
