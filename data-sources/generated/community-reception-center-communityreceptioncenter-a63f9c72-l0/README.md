# Community Reception Center

WorldWideView Rust data-source package for `arcgis.a63f9c72f72e.l0`.

ArcGIS FeatureServer layer 'CommunityReceptionCenter' from 'Community Reception Center'. Community Reception Centers are pre-designated facilities that provide evacuees with registration, public radiological monitoring and detection, reunification services, and information for congregate care centers. Not every community reception center will be used at the same time and local authorities will utilize the Emergency Alert System to prov

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a63f9c72f72e46ebb581b27e97818e4e
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/Community_Reception_Center/FeatureServer
- Layer: `CommunityReceptionCenter` (`esriGeometryPoint`)
- Owner: `FEMA_HQ_Preparedness_REPP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
