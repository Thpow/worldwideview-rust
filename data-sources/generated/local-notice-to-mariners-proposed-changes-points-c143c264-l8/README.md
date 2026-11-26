# Local Notice to Mariners — Proposed Changes - Points

WorldWideView Rust data-source package for `arcgis.c143c2640071.l8`.

ArcGIS FeatureServer layer 'Proposed Changes - Points' from 'Local_Notice_to_Mariners'. LNM (AWS dev data), feature hosted layer for Synergy USAIMS development environment mock-up control-base rest layers - for use in USAIMS Map Viewer and other dev gis content.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c143c264007142c395d37bacea77118a
- Service: https://services1.arcgis.com/gHEKbPyUl4JoMXql/arcgis/rest/services/Local_Notice_to_Mariners/FeatureServer
- Layer: `Proposed Changes - Points` (`esriGeometryPoint`)
- Owner: `NNlee_SynergyGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
