# franklin outline

WorldWideView Rust data-source package for `arcgis.9b40be3ea700.l0`.

ArcGIS FeatureServer layer 'franklin_outline' from 'franklin_outline'. This datalayer was created for the purposes of providing an up-to-date polygon version of the town boundaries for the 351 communites of the Commonwealth of Massachusetts. The legislative intent for some boundaries could not be mapped. Boundaries where that is true are identified in the attribute information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9b40be3ea7004bf1a6ae9aab19940914
- Service: https://services.arcgis.com/RnGD2wABK1ZIJL6a/arcgis/rest/services/franklin_outline/FeatureServer
- Layer: `franklin_outline` (`esriGeometryPolygon`)
- Owner: `dpw_townoffranklin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
