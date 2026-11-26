# HerrmineMap — Storm Damage

WorldWideView Rust data-source package for `arcgis.9434e426ee4b.l0`.

ArcGIS FeatureServer layer 'Storm Damage' from 'HerrmineMap'. Map points to mark damage from tropical storm herrmine

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9434e426ee4b44ffba5b9361ee983ba6
- Service: https://services.arcgis.com/5iWzb1srkjPDXmpL/arcgis/rest/services/HerrmineMap/FeatureServer
- Layer: `Storm Damage` (`esriGeometryPoint`)
- Owner: `jcenteno`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
