# California Active Fires Incidents

WorldWideView Rust data-source package for `arcgis.243eb85b8309.l0`.

ArcGIS FeatureServer layer 'California_Active_Fires_Incidents' from 'California_Active_Fires_Incidents'. This web layer contains data retrieved from "USA Current Wildfires" by Esri, and shows YTD wildfires in the State of California.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=243eb85b83094c2a99f0681eb38d88fc
- Service: https://services1.arcgis.com/0MSEUqKaxRlEPj5g/arcgis/rest/services/California_Active_Fires_Incidents/FeatureServer
- Layer: `California_Active_Fires_Incidents` (`esriGeometryPoint`)
- Owner: `mlaskin1_GISandData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
