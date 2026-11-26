# Farmington 08-15-25 — Hut

WorldWideView Rust data-source package for `arcgis.d0e66e5a80c1.l0`.

ArcGIS FeatureServer layer 'Hut' from 'Farmington 08-15-25'. Editable map for Farmington to be used by the local GC and SNOs QA team to inspect AsBuilt infrastructure.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d0e66e5a80c1485da5941162f3acb3e3
- Service: https://services-eu1.arcgis.com/aiYqGENiU4HdJYy1/arcgis/rest/services/Farmington_WFL1/FeatureServer
- Layer: `Hut` (`esriGeometryPoint`)
- Owner: `mdibbinsSNO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
