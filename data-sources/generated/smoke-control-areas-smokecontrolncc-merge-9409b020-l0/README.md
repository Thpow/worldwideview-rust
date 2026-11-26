# Smoke Control Areas — Smoke Control NCC Merge

WorldWideView Rust data-source package for `arcgis.9409b0209fcd.l0`.

ArcGIS FeatureServer layer 'SmokeControlNCC_Merge' from 'Smoke Control Areas'. Smoke Control Areas across Northumberland. These are areas where it is illegal to burn any unauthorised fuels and instead an exempt appliance must be used such as a fire, stove, boiler, cooker or heater. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9409b0209fcd45a487d4425275de394f
- Service: https://services2.arcgis.com/LrUbY6lLLgV3tEa5/arcgis/rest/services/SmokeControlZone/FeatureServer
- Layer: `SmokeControlNCC_Merge` (`esriGeometryPolygon`)
- Owner: `Gary.Park_ncc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
