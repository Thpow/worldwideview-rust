# Council Ward

WorldWideView Rust data-source package for `arcgis.8baf64c6c1aa.l0`.

ArcGIS FeatureServer layer 'Council Ward' from 'Council Ward'. This layer depicts the current council ward boundaries that define the areas represented of the 7 city council members in the City of Saint Paul. Updated 2023. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8baf64c6c1aa4aabb1677663b0606b65
- Service: https://services1.arcgis.com/9meaaHE3uiba0zr8/arcgis/rest/services/Council_Ward_/FeatureServer
- Layer: `Council Ward` (`esriGeometryPolygon`)
- Owner: `CityofSaintPaul`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
