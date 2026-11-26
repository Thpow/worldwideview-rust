# AGOL Service Publish FD EMS (Public VIEW) — POI Port Authority pt

WorldWideView Rust data-source package for `arcgis.7ec8597b7748.l0`.

ArcGIS FeatureServer layer 'POI_PortAuthority_pt' from 'AGOL_ServicePublish_FD_EMS (PUBLIC VIEW)'. This service shows the coverage of Fire Department districts and EMS service area, as confirmed in Oct 2020.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7ec8597b774842d7a093a25b68cd671c
- Service: https://services3.arcgis.com/K8W2oZWmBOVHwjhP/arcgis/rest/services/AOL_ServicePublish_FD_EMS/FeatureServer
- Layer: `POI_PortAuthority_pt` (`esriGeometryPoint`)
- Owner: `GIS_Admin_LaPorte`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
