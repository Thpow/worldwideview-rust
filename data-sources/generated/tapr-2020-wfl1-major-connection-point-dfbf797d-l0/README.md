# TAPR 2020 — Major Connection Point

WorldWideView Rust data-source package for `arcgis.dfbf797df7ae.l0`.

ArcGIS FeatureServer layer 'Major Connection Point' from 'TAPR_2020_WFL1'. TAPR

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dfbf797df7ae4d838ae904bd25fd8649
- Service: https://services9.arcgis.com/58OkQHOp7SaHMfRO/arcgis/rest/services/TAPR_2020_Final_WFL1/FeatureServer
- Layer: `Major Connection Point` (`esriGeometryPoint`)
- Owner: `arcgis_electranet`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
