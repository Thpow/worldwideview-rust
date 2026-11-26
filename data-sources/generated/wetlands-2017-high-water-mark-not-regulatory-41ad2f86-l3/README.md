# Wetlands — 2017 High Water Mark (not regulatory)

WorldWideView Rust data-source package for `arcgis.41ad2f865406.l3`.

ArcGIS FeatureServer layer '2017 High Water Mark (not regulatory) ' from 'Wetlands'. The purpose of the data is to identify and map areas likely to be wetland on the landscape. Statewide wetland mapping is conducted to assess the aerial extent and functional benefits over time when new aerial imagery is available. Methods use the most current wetland mapping techniques while recognizing that land use, degree of wetness at the time,

- ArcGIS item: https://www.arcgis.com/home/item.html?id=41ad2f865406414d9e380ef040a24438
- Service: https://enterprise.firstmap.delaware.gov/arcgis/rest/services/Hydrology/DE_Wetlands/FeatureServer
- Layer: `2017 High Water Mark (not regulatory) ` (`esriGeometryPolyline`)
- Owner: `bethanybeach_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
