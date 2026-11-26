# Joint Planning Areas — JPAs

WorldWideView Rust data-source package for `arcgis.e4e071001a54.l0`.

ArcGIS FeatureServer layer 'JPAs' from 'Joint Planning Areas'. Areas where cities and unincorporated communities have agreed to work together to achieve several different goals that support economic, environmental and planning efforts throughout the county. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e4e071001a5449709ec6f674a122fcde
- Service: https://services8.arcgis.com/FTrtUCmxaVKdPC5e/arcgis/rest/services/JPAs/FeatureServer
- Layer: `JPAs` (`esriGeometryPolygon`)
- Owner: `kevin.hill_sumtercountygis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
