# Red Meat — Alpaca

WorldWideView Rust data-source package for `arcgis.17aedde1e4ba.l0`.

ArcGIS FeatureServer layer 'Alpaca' from 'Red_Meat'. This feature service displays the locations of Provincially Licensed Meat Plants that process red meat.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=17aedde1e4ba4c6e81d6fd69853f1077
- Service: https://services1.arcgis.com/pbmLC0kii9WWwA29/arcgis/rest/services/Red_Meat/FeatureServer
- Layer: `Alpaca` (`esriGeometryPoint`)
- Owner: `OMAFRAGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
