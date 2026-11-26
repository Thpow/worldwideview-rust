# Yemen Conflict — Processing Plants

WorldWideView Rust data-source package for `arcgis.c89eb60335a0.l23`.

ArcGIS FeatureServer layer 'ProcessingPlants' from 'Yemen Conflict_WFL1'. Map of Yemen battles, oil and gas features, and administrative boundaries. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c89eb60335a0497bb47d9ce98efca5af
- Service: https://services1.arcgis.com/ZIL9uO234SBBPGL7/arcgis/rest/services/Yemen_Conflict_WFL1/FeatureServer
- Layer: `ProcessingPlants` (`esriGeometryPoint`)
- Owner: `dborrell_USCSSI`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
