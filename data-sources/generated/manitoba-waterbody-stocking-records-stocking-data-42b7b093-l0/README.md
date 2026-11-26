# Manitoba Waterbody Stocking Records — Stocking Data

WorldWideView Rust data-source package for `arcgis.42b7b0930d30.l0`.

ArcGIS FeatureServer layer 'Stocking_Data' from 'Manitoba_Waterbody_Stocking_Records'. This dataset contains information on fish stockings since 1917 in Manitoba waterbodies with details on date of stocking, amount of fish, size of fish and species of fish.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=42b7b0930d304ea4a5457cf046507253
- Service: https://services.arcgis.com/mMUesHYPkXjaFGfS/arcgis/rest/services/Manitoba_Waterbody_Stocking_Records/FeatureServer
- Layer: `Stocking_Data` (`esriGeometryPoint`)
- Owner: `Manitoba_Government`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
