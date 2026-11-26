# Sanitary Sewer mso — Sanitary System Valve

WorldWideView Rust data-source package for `arcgis.118dcb270d71.l0`.

ArcGIS FeatureServer layer 'Sanitary System Valve' from 'Sanitary Sewer_mso'. City of Missoula authoritative data service for the sanitary sewer infrastructure connected to the municipal system. Data includes valves, manholes, tanks, lift stations, and mains. City-owned as well as infrastructure owned by others is shown.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=118dcb270d714780a9f65b830c5e836f
- Service: https://services.arcgis.com/HfwHS0BxZBQ1E5DY/arcgis/rest/services/Sanitary_Sewer_mso/FeatureServer
- Layer: `Sanitary System Valve` (`esriGeometryPoint`)
- Owner: `svcgisdatainterop`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
