# Deutsche Bahn Streckennetz — DB Geo Streckennetz

WorldWideView Rust data-source package for `arcgis.3de5d6d8f9ea.l0`.

ArcGIS FeatureServer layer 'DB_Geo_Streckennetz' from 'Deutsche Bahn Streckennetz'. Geoinformationen zu Strecken des Schienenverkehrsnetzes. Stand: 2020

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3de5d6d8f9ea43d7a243b6beee0a2e2b
- Service: https://services2.arcgis.com/jUpNdisbWqRpMo35/arcgis/rest/services/DB_Geo_Streckennetz/FeatureServer
- Layer: `DB_Geo_Streckennetz` (`esriGeometryPolyline`)
- Owner: `esri_DE_content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
