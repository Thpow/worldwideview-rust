# NPP Evacuation Route Segments — Evac Routes Segments

WorldWideView Rust data-source package for `arcgis.05169d26c564.l0`.

ArcGIS FeatureServer layer 'EvacRoutesSegments' from 'NPP Evacuation Route Segments'. This layer illustrates evacuation routes from emergency planning zones to community reception centers. These routes are defined in local and state plans and were traced from the HERE road network for North America. Links containing the route information from Evacuation Time Estimates on NRC ADAMS and Public Information Mailers are included as refer

- ArcGIS item: https://www.arcgis.com/home/item.html?id=05169d26c5644e08b76924a7d58037a6
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/NPP_Evacuation_Route_Segments/FeatureServer
- Layer: `EvacRoutesSegments` (`esriGeometryPolyline`)
- Owner: `FEMA_HQ_Preparedness_REPP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
