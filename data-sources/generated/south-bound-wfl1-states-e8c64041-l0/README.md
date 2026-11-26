# South Bound — States

WorldWideView Rust data-source package for `arcgis.e8c6404197bb.l0`.

ArcGIS FeatureServer layer 'States' from 'South_Bound_WFL1'. Maps are derived from hundreds of millions of data points analyzed to map dimensions of life in the United States. The resulting maps underline, in demographic, cultural, and historical terms the resilience of that place we call the South.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e8c6404197bb476eb30c334555ed0689
- Service: https://services1.arcgis.com/LHR3xygGZdtJuI79/arcgis/rest/services/South_Bound_WFL1/FeatureServer
- Layer: `States` (`esriGeometryPolygon`)
- Owner: `RLBUNCH_uncg`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
