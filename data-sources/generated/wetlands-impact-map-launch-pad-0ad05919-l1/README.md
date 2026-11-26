# Wetlands Impact Map — Launch Pad

WorldWideView Rust data-source package for `arcgis.0ad059197153.l1`.

ArcGIS FeatureServer layer 'Launch_Pad' from 'Wetlands Impact Map'. This map shows the wetland environmental impact as part of a feasibility study for new SpaceX launch site in Boca Chica

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0ad05919715341b4b586232b30cae7d3
- Service: https://services.arcgis.com/8vL8ZFWfQxhb4uIP/arcgis/rest/services/Wetlands_Impact_Map/FeatureServer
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
