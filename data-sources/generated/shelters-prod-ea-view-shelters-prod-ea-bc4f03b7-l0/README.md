# Shelters Prod EA view — Shelters Prod EA

WorldWideView Rust data-source package for `arcgis.bc4f03b7ec3e.l0`.

ArcGIS FeatureServer layer 'Shelters_Prod_EA' from 'Shelters_Prod_EA view'. Publicly accessible geographic layer displaying active American Red Cross shelter locations and operational status information sourced from the American Red Cross National Sheltering System. Updated approximately every 60 seconds to support situational awareness and emergency response coordination.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bc4f03b7ec3e4c8d86c3e2ebcd92e047
- Service: https://services.arcgis.com/pGfbNJoYypmNq86F/arcgis/rest/services/Shelters_Prod_EA_view/FeatureServer
- Layer: `Shelters_Prod_EA` (`esriGeometryPoint`)
- Owner: `WebEOC_Serv`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
