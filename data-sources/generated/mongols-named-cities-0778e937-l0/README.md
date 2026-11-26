# Mongols — named cities

WorldWideView Rust data-source package for `arcgis.0778e937bbbe.l0`.

ArcGIS FeatureServer layer 'named_cities' from 'Mongols'. Map to explore the expansion of the Mongols betwen 1206 and 1346.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0778e937bbbe4cc4b16e5195e98017fd
- Service: https://services1.arcgis.com/TQSFiGYN0xveoERF/arcgis/rest/services/Mongols/FeatureServer
- Layer: `named_cities` (`esriGeometryMultipoint`)
- Owner: `vgagis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
