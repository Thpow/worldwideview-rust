# Muni Assets — Storm Catchbasin

WorldWideView Rust data-source package for `arcgis.6c607751670d.l0`.

ArcGIS FeatureServer layer 'StormCatchbasin' from 'Muni_Assets'. Assets

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6c607751670d4796aafc7a6b9fe2e304
- Service: https://services3.arcgis.com/NETAumTem9stkGmU/arcgis/rest/services/Muni_Assets_09152021/FeatureServer
- Layer: `StormCatchbasin` (`esriGeometryPoint`)
- Owner: `stephaniejennings`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
