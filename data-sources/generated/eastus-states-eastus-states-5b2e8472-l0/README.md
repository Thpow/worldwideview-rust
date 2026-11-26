# eastUS states

WorldWideView Rust data-source package for `arcgis.5b2e8472bdc3.l0`.

ArcGIS FeatureServer layer 'eastUS_states' from 'eastUS_states'. A feature layer of states in the eastern United States. This map layer is associated with the Tree Atlas, a component of the Forest Ecosystem Atlas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5b2e8472bdc34642bd41a5d0915f3924
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/eastUS_states/FeatureServer
- Layer: `eastUS_states` (`esriGeometryPolygon`)
- Owner: `USFSNorthResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
