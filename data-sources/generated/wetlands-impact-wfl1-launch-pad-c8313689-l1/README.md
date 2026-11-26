# Wetlands Impact — Launch Pad

WorldWideView Rust data-source package for `arcgis.c83136892d5b.l1`.

ArcGIS FeatureServer layer 'Launch_Pad' from 'Wetlands Impact_WFL1'. Spaceport Feasibility Study for new SpaceX launch site in Boca Chica

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c83136892d5b412c8abc629599e047ce
- Service: https://services.arcgis.com/8vL8ZFWfQxhb4uIP/arcgis/rest/services/Wetlands_Impact_WFL1/FeatureServer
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
