# Nuclear Power Plant Evacuation Routes

WorldWideView Rust data-source package for `arcgis.76e4c545377e.l0`.

ArcGIS FeatureServer layer 'Nuclear_Power_Plant_Evacuation_Routes_' from 'Nuclear Power Plant Evacuation Routes '. Evacuation routes for each nuclear power plant in Pennsylvania, designed to guide traffic away from each nuclear power plant and outside of the emergency preparedness zone (EPZ). This data needs to be validated with PennDOT. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=76e4c545377e485faac22a40a0e8a461
- Service: https://services2.arcgis.com/xtuWQvb2YQnp0z3F/arcgis/rest/services/Nuclear_Power_Plant_Evacuation_Routes_/FeatureServer
- Layer: `Nuclear_Power_Plant_Evacuation_Routes_` (`esriGeometryPolyline`)
- Owner: `pema_gis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
