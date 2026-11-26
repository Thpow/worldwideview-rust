# N. California Cell Towers — NorCalCell

WorldWideView Rust data-source package for `arcgis.96a2a768c3c0.l0`.

ArcGIS FeatureServer layer 'NorCalCell' from 'N. California Cell Towers'. Cell tower locations in Northern California based on FCC data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=96a2a768c3c044fca9ca5a0691bad014
- Service: https://services.arcgis.com/KxjeJypn9YBbyFQV/arcgis/rest/services/NorCalCell/FeatureServer
- Layer: `NorCalCell` (`esriGeometryPoint`)
- Owner: `edDataZone`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
