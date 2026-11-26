# concept network view — concept network

WorldWideView Rust data-source package for `arcgis.64d1bb62fd23.l0`.

ArcGIS FeatureServer layer 'concept network' from 'concept_network_view'. Working design for a buoy array in and around the Southern New England Wind Energy Area

- ArcGIS item: https://www.arcgis.com/home/item.html?id=64d1bb62fd234afea22e7ff0c494659b
- Service: https://services7.arcgis.com/mx8i7VDZAW3B3HQ6/arcgis/rest/services/concept_network_view/FeatureServer
- Layer: `concept network` (`esriGeometryPoint`)
- Owner: `katybland`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
