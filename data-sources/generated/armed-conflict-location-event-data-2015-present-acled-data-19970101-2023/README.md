# Armed Conflict Location & Event Data, 2015 - Present (ACLED)

WorldWideView Rust data-source package for `arcgis.660c82201561.l5`.

ArcGIS FeatureServer layer 'data_19970101_20230322' from 'Armed Conflict Location & Event Data, 2015 - Present (ACLED)'. This feature layer displays daily updates on reported incidences of political violence or demonstrations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=660c8220156148af8ad3b923e4524354
- Service: https://services7.arcgis.com/IyvyFk20mB7Wpc95/arcgis/rest/services/ACLED_1997_Present/FeatureServer
- Layer: `data_19970101_20230322` (`esriGeometryPoint`)
- Owner: `sdgs.today`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
