# Sweet Home Public Infrastructure Public View — Junction Boxes

WorldWideView Rust data-source package for `arcgis.9d55be543afc.l2`.

ArcGIS FeatureServer layer 'Junction Boxes' from 'Sweet Home Public Infrastructure Public View'. A map of the City of Sweet Home public infrastructure. Layers include water utility, sanitary sewer utility, and stormwater utility.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9d55be543afc498a867d2747c73b6e4d
- Service: https://services3.arcgis.com/BsoDXITBbyVjvV7L/arcgis/rest/services/Sweet_Home_Public_Infrastructure_Public_View/FeatureServer
- Layer: `Junction Boxes` (`esriGeometryPoint`)
- Owner: `lgideonSH`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
