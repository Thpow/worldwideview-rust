# World Countries Generalized: World_Countries_Generalized

WorldWideView Rust data-source package for `arcgis.2b93b06dc0dc.l0`.

ArcGIS FeatureServer layer 'World_Countries_Generalized' from 'World Countries Generalized'. World Countries Generalized represents generalized boundaries for the countries of the world in 2022. Sources: Esri, Garmin, and U.S. Central Intelligence Agency (The World Factbook).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2b93b06dc0dc4e809d3c8db5cb96ba69
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/World_Countries_(Generalized)/FeatureServer
- Layer: `World_Countries_Generalized` (`esriGeometryPolygon`)
- Owner: `esri_dm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
