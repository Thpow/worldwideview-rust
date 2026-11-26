# Solar Deactivation Layers — Airey Territory

WorldWideView Rust data-source package for `arcgis.6aea210dd006.l1`.

ArcGIS FeatureServer layer 'Airey_Territory' from 'Solar_Deactivation_Layers'. These are the substation boundaries where solar is restricted.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6aea210dd00640c6ad562d05fd45c49a
- Service: https://services3.arcgis.com/uBaTNMlEPqpQNexu/arcgis/rest/services/Solar_Deactivation_Layers/FeatureServer
- Layer: `Airey_Territory` (`esriGeometryPolygon`)
- Owner: `ChoptankAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
