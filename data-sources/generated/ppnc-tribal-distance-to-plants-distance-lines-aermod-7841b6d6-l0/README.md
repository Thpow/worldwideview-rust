# PPNC Tribal Distance to Plants — Distance Lines Aermod

WorldWideView Rust data-source package for `arcgis.7841b6d68aa6.l0`.

ArcGIS FeatureServer layer 'Distance_Lines_Aermod' from 'PPNC Tribal Distance to Plants'. Distance to plants within 50 miles of tribal areas. For AERMOD and HYSPLIT dashboards within PPNC.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7841b6d68aa64743babad45754884c94
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/Tribal_Distance_to_Plants/FeatureServer
- Layer: `Distance_Lines_Aermod` (`esriGeometryPolyline`)
- Owner: `wrenner.rylee_EPAEXT`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
