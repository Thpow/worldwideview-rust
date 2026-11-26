# World Airfields

WorldWideView Rust data-source package for `arcgis.0cc3ab28ce78.l0`.

ArcGIS FeatureServer layer 'WorldAirfields' from 'WorldAirfields'. OurAirports is a free site where visitors can explore the world's airports, read other people's comments, and leave their own. The help pages have information to get you started. The site is dedicated to both passengers and pilots. -ourairports.com

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0cc3ab28ce7847c5b856154e9d84c687
- Service: https://services.arcgis.com/hRUr1F8lE8Jq2uJo/arcgis/rest/services/WorldAirfields/FeatureServer
- Layer: `WorldAirfields` (`esriGeometryPoint`)
- Owner: `jbauer_federal`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
