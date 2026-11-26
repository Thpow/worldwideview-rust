# RPG — Raptor Nest

WorldWideView Rust data-source package for `arcgis.2daac305eae0.l3`.

ArcGIS FeatureServer layer 'Raptor_Nest' from 'RPG'. RPG Field-Collected Data

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2daac305eae04572b7e7d00f4d132ce9
- Service: https://services7.arcgis.com/hM64JlcTb9I6RENl/arcgis/rest/services/RPG/FeatureServer
- Layer: `Raptor_Nest` (`esriGeometryPoint`)
- Owner: `bhoeppner_rpgres`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
