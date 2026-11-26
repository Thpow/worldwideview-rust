# Marine Artificial Reefs Map — Reef Material

WorldWideView Rust data-source package for `arcgis.3465a3691479.l0`.

ArcGIS FeatureServer layer 'Reef Material' from 'Marine_Artificial_Reefs_Map'. Location of Artificial Reefs Offshore of South Carolina. Reef data is provided by the Office of Fisheries Management-Marine Division of the SC Department of Natural Resources

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3465a369147943c098c4eed08f8dd0cb
- Service: https://services.arcgis.com/acgZYxoN5Oj8pDLa/arcgis/rest/services/Marine_Artificial_Reefs_Map/FeatureServer
- Layer: `Reef Material` (`esriGeometryPoint`)
- Owner: `MisuraD_scdnr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
