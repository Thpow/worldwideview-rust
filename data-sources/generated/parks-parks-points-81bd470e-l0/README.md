# Parks — Parks Points

WorldWideView Rust data-source package for `arcgis.81bd470e4640.l0`.

ArcGIS FeatureServer layer 'Parks Points' from 'Parks'. Points created from current Parks (polygon) layer on 5/2/23 Parks layer information: Edits thru 2/27/23 Pcts 3 and 4 noted 2/10/23 AD DYESS changed back to PCT 3 after election, other minor changes, all noted EDITS 5/18/22 reflect AD Dyess, Rothwood ***NOV 1, 2021 Precinct revisions to reflect new redistricting changes in Commissioners Precincts. S

- ArcGIS item: https://www.arcgis.com/home/item.html?id=81bd470e46404c738b45f64a3abfb70b
- Service: https://services.arcgis.com/su8ic9KbA7PYVxPS/arcgis/rest/services/Parks/FeatureServer
- Layer: `Parks Points` (`esriGeometryPoint`)
- Owner: `HarrisCountyGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
