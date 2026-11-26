# Potable Water — PW Prvs

WorldWideView Rust data-source package for `arcgis.0c27440c0fd4.l0`.

ArcGIS FeatureServer layer 'PW_PRVs' from 'Potable Water'. Potable water utilities layers for Palisade Town

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0c27440c0fd447b3b3ca413ad1fa8753
- Service: https://services.arcgis.com/WyC9ojqxKuw9YecQ/arcgis/rest/services/Potable_Water/FeatureServer
- Layer: `PW_PRVs` (`esriGeometryPoint`)
- Owner: `PalisadeTown`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
