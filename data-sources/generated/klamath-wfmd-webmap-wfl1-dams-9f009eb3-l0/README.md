# Klamath WFMD Webmap — Dams

WorldWideView Rust data-source package for `arcgis.9f009eb36031.l0`.

ArcGIS FeatureServer layer 'Dams' from 'Klamath WFMD Webmap_WFL1'. Webmap to support the Klamath Basin World Fish Migration Day StoryMap

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9f009eb36031400eb42f826e0e6f23e9
- Service: https://services.arcgis.com/kpMKjjLr8H1rZ4XO/arcgis/rest/services/Klamath_WFMD_Webmap_WFL1/FeatureServer
- Layer: `Dams` (`esriGeometryPoint`)
- Owner: `PSMFC_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
