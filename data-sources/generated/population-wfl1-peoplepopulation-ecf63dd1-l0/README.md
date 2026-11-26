# People Population

WorldWideView Rust data-source package for `arcgis.ecf63dd1e2cc.l0`.

ArcGIS FeatureServer layer 'PeoplePopulation' from 'Population_WFL1'. Total population of both people and livestock from 2000-2023 for the 5 ASAL counties prone to drought.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ecf63dd1e2cc47eeb2583a543800c548
- Service: https://services1.arcgis.com/IQkrFigagkCSClLX/arcgis/rest/services/Population_WFL1/FeatureServer
- Layer: `PeoplePopulation` (`esriGeometryPolygon`)
- Owner: `SolutionsEngineers`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
