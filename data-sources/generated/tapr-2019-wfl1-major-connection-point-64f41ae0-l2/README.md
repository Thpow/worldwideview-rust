# TAPR 2019 — Major Connection Point

WorldWideView Rust data-source package for `arcgis.64f41ae0bf82.l2`.

ArcGIS FeatureServer layer 'Major Connection Point' from 'TAPR_2019_WFL1'. TAPR

- ArcGIS item: https://www.arcgis.com/home/item.html?id=64f41ae0bf824424a7fe54f0aa29bef6
- Service: https://services9.arcgis.com/58OkQHOp7SaHMfRO/arcgis/rest/services/TAPR_WFL1/FeatureServer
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
