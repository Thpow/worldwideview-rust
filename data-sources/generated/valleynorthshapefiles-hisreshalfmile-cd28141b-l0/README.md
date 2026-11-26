# Valley North Shapefiles — His Res Half Mile

WorldWideView Rust data-source package for `arcgis.cd28141bf95c.l0`.

ArcGIS FeatureServer layer 'HisResHalfMile' from 'ValleyNorthShapefiles'. A map of proposed 765 kV transmission lines through Jefferson County WV.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cd28141bf95c4d58a55a840d70fce1d4
- Service: https://services9.arcgis.com/XHPMHLtcwUiGJ0nS/arcgis/rest/services/ValleyNorthShapefiles/FeatureServer
- Layer: `HisResHalfMile` (`esriGeometryPoint`)
- Owner: `rpierce_JCWVGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
