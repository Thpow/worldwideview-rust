# ClayCoMS — Voting Place

WorldWideView Rust data-source package for `arcgis.18ba23796131.l0`.

ArcGIS FeatureServer layer 'Voting Place' from 'ClayCoMS'. Clay County Data

- ArcGIS item: https://www.arcgis.com/home/item.html?id=18ba237961314b518ecd0ac798b334a0
- Service: https://services2.arcgis.com/kQPfxbSKhIDcSFXL/arcgis/rest/services/ClayCoMS/FeatureServer
- Layer: `Voting Place` (`esriGeometryPoint`)
- Owner: `GTPDD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
