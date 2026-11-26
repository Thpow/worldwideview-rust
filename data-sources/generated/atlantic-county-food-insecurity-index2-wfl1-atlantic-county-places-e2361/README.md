# Atlantic County Food Insecurity Index2 — Atlantic County Places

WorldWideView Rust data-source package for `arcgis.e2361d856f88.l3`.

ArcGIS FeatureServer layer 'Atlantic_County_Places' from 'Atlantic County Food Insecurity Index2_WFL1'. This Food Insecurity Index was created by using American Community Survey data from the 2019 Census. The index is broken down into census tracts and was created for the Casino Reinvestment Development Authority. This map was created by Stockton University students Brandon McAlister and Justin Duley, supervised by Dr. Fan.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e2361d856f884fb3ba10d5295632acc5
- Service: https://services6.arcgis.com/EDFKKZivVyfUwPAb/arcgis/rest/services/Atlantic_County_Food_Insecurity_Index2_WFL1/FeatureServer
- Layer: `Atlantic_County_Places` (`esriGeometryPoint`)
- Owner: `Z00323958_StocktonU`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
