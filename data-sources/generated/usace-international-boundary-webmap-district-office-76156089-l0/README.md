# USACE International Boundary Webmap — District Office

WorldWideView Rust data-source package for `arcgis.761560897452.l0`.

ArcGIS FeatureServer layer 'District Office' from 'USACE_International_Boundary_Webmap'. This feature service shows district and division offices, headquarters, and the civil works, regulatory, and military jurisdictions of the US Army Corps of Engineers (USACE). Public Affairs Office information is included.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=761560897452417cb838bf48a0a57dff
- Service: https://services7.arcgis.com/n1YM8pTrFmm7L4hs/arcgis/rest/services/USACE_International_Boundary_WebmapNew/FeatureServer
- Layer: `District Office` (`esriGeometryPoint`)
- Owner: `usace_erd_aep`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
