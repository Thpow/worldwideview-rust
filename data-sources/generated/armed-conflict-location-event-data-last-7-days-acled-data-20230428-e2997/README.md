# Armed Conflict Location & Event Data, Last 7 Days (ACLED)

WorldWideView Rust data-source package for `arcgis.e29978c59366.l1`.

ArcGIS FeatureServer layer 'data_20230428' from 'Armed Conflict Location & Event Data, Last 7 Days (ACLED)'. This feature layer displays daily updates on reported incidences of political violence or demonstrations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e29978c593664b06907080d9154a33c1
- Service: https://services7.arcgis.com/IyvyFk20mB7Wpc95/arcgis/rest/services/ACLED_past_week_view/FeatureServer
- Layer: `data_20230428` (`esriGeometryPoint`)
- Owner: `sdgs.today`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
