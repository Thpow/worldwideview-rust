# Round 1 Solicitation Electric Fuel Corridor Groups (updated December 2023) — Round 1

WorldWideView Rust data-source package for `arcgis.1a14bfb49570.l0`.

ArcGIS FeatureServer layer 'Round_1_Solicitation_Dec2023' from 'Round 1 Solicitation Electric Fuel Corridor Groups (updated December 2023)'. This layer includes the groups for Round 1 of California's NEVI Funding Program. California-designated electric fuel corridors are grouped by location and number of new charging stations required under NEVI. Users can click on a corridor segment to see the start and end points of the segment. A pop-up window will appear that identifies the corridor

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1a14bfb4957044008a062e2bf4b6288c
- Service: https://services3.arcgis.com/bWPjFyq029ChCGur/arcgis/rest/services/Round_1_Solicitation_Dec2023/FeatureServer
- Layer: `Round_1_Solicitation_Dec2023` (`esriGeometryPolyline`)
- Owner: `THoang_CAEnergy`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
