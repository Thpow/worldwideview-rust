# Utah Natural Hazard Indicators By Geography — Natural Hazard Summaries - Census Designated

WorldWideView Rust data-source package for `arcgis.4fd46c9db537.l0`.

ArcGIS FeatureServer layer 'Natural Hazard Summaries - Census Designated Places' from 'Utah Natural Hazard Indicators By Geography'. Multi-scale Utah geography layers summarizing avalanche, earthquake, flooding, geologic hazard, wildfire, drought, and dam incident indicators. Current primary use case is the Natural Hazard Inventory Web Map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4fd46c9db53743fba40de71eb1a018ed
- Service: https://services6.arcgis.com/KaHXE9OkiB9e63uE/arcgis/rest/services/60723845_NHI_Geographies_Community_Explorer/FeatureServer
- Layer: `Natural Hazard Summaries - Census Designated Places` (`esriGeometryPolygon`)
- Owner: `austin.beck_utah_em`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
