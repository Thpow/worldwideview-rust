# Legan Building Infrastructure — First Aid Site

WorldWideView Rust data-source package for `arcgis.2d7ad27d5184.l1`.

ArcGIS FeatureServer layer 'First Aid Site' from 'Legan Building Infrastructure'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2d7ad27d51844ac4944838deadeeb0df
- Service: https://services2.arcgis.com/o1UEmbZ50jHGrIQM/arcgis/rest/services/Legan_Building_Infrastructure/FeatureServer
- Layer: `First Aid Site` (`esriGeometryPoint`)
- Owner: `DanrocGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
