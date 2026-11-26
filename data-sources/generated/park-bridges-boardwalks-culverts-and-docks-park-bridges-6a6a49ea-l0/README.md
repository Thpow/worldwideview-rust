# Park Bridges, Boardwalks, Culverts, and Docks — Park Bridges

WorldWideView Rust data-source package for `arcgis.6a6a49ea6ee9.l0`.

ArcGIS FeatureServer layer 'Park Bridges' from 'Park Bridges, Boardwalks, Culverts, and Docks'. Bridges, boardwalks, docks, piers, and culverts 24 inches in diameter or greater on Montgomery Parks parkland that are maintained by Montgomery Parks or other agencies.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6a6a49ea6ee945b286fd2d115e65d730
- Service: https://montgomeryplans.org/server/rest/services/EnvironmentalEngineering/ParkBridges_Pt/FeatureServer
- Layer: `Park Bridges` (`esriGeometryPoint`)
- Owner: `tiffany.wu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
