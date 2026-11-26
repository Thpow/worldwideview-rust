# Utilities — Substations

WorldWideView Rust data-source package for `arcgis.654271541eec.l1`.

ArcGIS FeatureServer layer 'Substations' from 'Utilities'. A map of polygons indicating broadband internet service providers, lines indicating 3 phase power, and points indicating the location of cell towers and power substations in Washington County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=654271541eec433da3c69dfcff045f96
- Service: https://services1.arcgis.com/Hi6kEmQzn9cl2oYk/arcgis/rest/services/Utilities/FeatureServer
- Layer: `Substations` (`esriGeometryPoint`)
- Owner: `ummgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
