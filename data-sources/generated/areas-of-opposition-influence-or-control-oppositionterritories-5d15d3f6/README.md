# Areas of Opposition Influence or Control — Opposition Territories

WorldWideView Rust data-source package for `arcgis.5d15d3f62acb.l0`.

ArcGIS FeatureServer layer 'OppositionTerritories' from 'Areas of Opposition Influence or Control'. Approximate areas of opposition influence, as of March 31, 2017. Includes coverage for Yemen, Somalia, and Nigeria.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5d15d3f62acb4b62b86de1f20ac67794
- Service: https://services.arcgis.com/nzS0F0zdNLvs7nc8/arcgis/rest/services/OppositionTerritories/FeatureServer
- Layer: `OppositionTerritories` (`esriGeometryPolygon`)
- Owner: `StoryMaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
