# Administrative Areas WB — admin areas web

WorldWideView Rust data-source package for `arcgis.18c792de484c.l0`.

ArcGIS FeatureServer layer 'admin_areas_web' from 'Administrative_Areas_WB'. Administrative boundaries of the Palestinian Authority in the West Bank downloaded from Humanitarian Data Exchange. The data is sourced from the Palestinian Authority Ministry of Planning and from the year 2016.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=18c792de484c421a8cc64036900b43aa
- Service: https://services.arcgis.com/PreAgUje3h7wiyyM/arcgis/rest/services/Administrative_Areas_WB/FeatureServer
- Layer: `admin_areas_web` (`esriGeometryPolygon`)
- Owner: `CurleySp2018`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
