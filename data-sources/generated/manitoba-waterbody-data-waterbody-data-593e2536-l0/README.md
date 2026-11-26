# Manitoba Waterbody Data

WorldWideView Rust data-source package for `arcgis.593e253698a6.l0`.

ArcGIS FeatureServer layer 'Waterbody_Data' from 'Manitoba_Waterbody_Data'. This point feature layer contains both general and detailed information on waterbodies in Manitoba which are associated with the Lake Information for Anglers program.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=593e253698a648e88789a661832b2ac0
- Service: https://services.arcgis.com/mMUesHYPkXjaFGfS/arcgis/rest/services/Manitoba_Waterbody_Data/FeatureServer
- Layer: `Waterbody_Data` (`esriGeometryPoint`)
- Owner: `Manitoba_Government`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
