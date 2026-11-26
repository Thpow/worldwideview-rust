# Wildfire

WorldWideView Rust data-source package for `arcgis.915a914fbf09.l0`.

ArcGIS FeatureServer layer 'Wildfire' from 'Wildfire'. Feature layer generated from Overlay layers

- ArcGIS item: https://www.arcgis.com/home/item.html?id=915a914fbf09418598d0be2b2d046bd6
- Service: https://services8.arcgis.com/TUGBWGysVz0eHF6k/arcgis/rest/services/Wildfire/FeatureServer
- Layer: `Wildfire` (`esriGeometryPoint`)
- Owner: `vamsi.revuru`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
