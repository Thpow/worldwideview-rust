# Utilities — Substations (ToraSCEC)

WorldWideView Rust data-source package for `arcgis.84e927b02b7d.l1`.

ArcGIS FeatureServer layer 'Substations' from 'Utilities'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=84e927b02b7d4723bc5709f411a83ecc
- Service: https://services5.arcgis.com/qSt2aGzXtminsti6/arcgis/rest/services/Utilities/FeatureServer
- Layer: `Substations` (`esriGeometryPoint`)
- Owner: `ToraSCEC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
