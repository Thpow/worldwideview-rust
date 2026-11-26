# World Countries: World_Countries

WorldWideView Rust data-source package for `arcgis.ac80670eb213.l0`.

ArcGIS FeatureServer layer 'World_Countries' from 'World Countries'. World Countries represents the boundaries for the countries of the world in December 2023.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ac80670eb213440ea5899bbf92a04998
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/World_Countries/FeatureServer
- Layer: `World_Countries` (`esriGeometryPolygon`)
- Owner: `esri_dm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
