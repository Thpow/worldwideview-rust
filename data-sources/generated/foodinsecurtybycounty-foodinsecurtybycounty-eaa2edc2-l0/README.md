# Food Insecurty By County

WorldWideView Rust data-source package for `arcgis.eaa2edc231dd.l0`.

ArcGIS FeatureServer layer 'FoodInsecurtyByCounty' from 'FoodInsecurtyByCounty'. Food insecurity estimates from MFB_FANO_Projections_March 2021_FoodInsecurity.xlsx joined to counties. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=eaa2edc231dd4bacb9441dcc6bee33aa
- Service: https://services6.arcgis.com/z5rKj2pMbYQAvHJ4/arcgis/rest/services/FoodInsecurtyByCounty/FeatureServer
- Layer: `FoodInsecurtyByCounty` (`esriGeometryPolygon`)
- Owner: `Hawk2.0`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
