# Political Boundaries - States and Provinces — World Administrative Divisions

WorldWideView Rust data-source package for `arcgis.cccd798cdd64.l0`.

ArcGIS FeatureServer layer 'World_Administrative_Divisions' from 'Political Boundaries - States and Provinces'. Political boundaries around the world separate cities, counties, provinces, states, or countries. Explore different administrative boundaries with this map. This 2020 political boundary data is from Garmin International and the United States Central Intelligence Agency The World Factbook and compiled by Esri.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cccd798cdd6443da9346be7185ffdcbc
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/World_Administrative_Divisions/FeatureServer
- Layer: `World_Administrative_Divisions` (`esriGeometryPolygon`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
