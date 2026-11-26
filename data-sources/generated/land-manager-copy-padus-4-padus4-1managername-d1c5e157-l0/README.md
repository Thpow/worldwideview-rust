# Land Manager Copy (PADUS 4): PADUS4_1ManagerName

WorldWideView Rust data-source package for `arcgis.d1c5e157c158.l0`.

ArcGIS FeatureServer layer 'PADUS4_1ManagerName' from 'Land Manager Copy (PADUS 4)'. PAD-US Manager Name - Service representing fine level manager or administrative agency name standardized for the Nation (USFS, BLM, State Fish and Wildlife, State Parks and Rec, City, NGO, etc). This map is based on the PAD-US Combined Proclamation, Marine, Fee, Designation, Easement feature class. DOD and Tribal areas shown with 50% transparency. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d1c5e157c158413f9dd1028ec848b55a
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/Manager_Name_PADUS/FeatureServer
- Layer: `PADUS4_1ManagerName` (`esriGeometryPolygon`)
- Owner: `PCTA_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
