# General Site Map — Launch Pad

WorldWideView Rust data-source package for `arcgis.829ad2109a28.l1`.

ArcGIS FeatureServer layer 'Launch_Pad' from 'General Site Map'. Spaceport Feasibility Study for a potential SpaceX launch site in Boca Chica, TX.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=829ad2109a284338a866716637a3ff4f
- Service: https://services.arcgis.com/8vL8ZFWfQxhb4uIP/arcgis/rest/services/General_Site_Map/FeatureServer
- Layer: `Launch_Pad` (`esriGeometryPoint`)
- Owner: `warren.byargeon@g.austincc.edu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
