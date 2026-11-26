# Statewide Landslide Information Database for Oregon (SLIDO) — Index LS Studies

WorldWideView Rust data-source package for `arcgis.2052a56a76c5.l0`.

ArcGIS FeatureServer layer 'Index_LS_Studies' from 'Statewide Landslide Information Database for Oregon (SLIDO)'. This database is an inventory map of existing landslide studies included in SLIDO-4.5. The landslide inventory (deposits, scarp flanks, and scarp lines) is one of the essential data layers used to delineate regional landslide susceptibility. This inventory is not regulatory, and revisions can happen when new information regarding landslides is foun

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2052a56a76c54c1ab261edb04a5d05bb
- Service: https://services8.arcgis.com/8PAo5HGmvRMlF2eU/arcgis/rest/services/SLIDO_Release_4p5_wMetadata_gdb/FeatureServer
- Layer: `Index_LS_Studies` (`esriGeometryPoint`)
- Owner: `OR_FRAMEWORK`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
