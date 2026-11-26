# Arc Reader Data — Address Points

WorldWideView Rust data-source package for `arcgis.0f81ecea1448.l1`.

ArcGIS FeatureServer layer 'Address Points' from 'ArcReaderData'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0f81ecea144846aba811fb2668356a23
- Service: https://services1.arcgis.com/59960rq18IxUcAVI/arcgis/rest/services/ArcReaderData/FeatureServer
- Layer: `Address Points` (`esriGeometryPoint`)
- Owner: `GISpickens`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
