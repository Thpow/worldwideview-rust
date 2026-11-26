# School Meal Locations Public — SchoolMeal Locations

WorldWideView Rust data-source package for `arcgis.26a68b43608e.l0`.

ArcGIS FeatureServer layer 'SchoolMeal_Locations' from 'School Meal Locations_Public'. Pittsfield Public Schools is providing grab-and-go breakfast and lunch items to children in the city during school closure through April 7.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=26a68b43608e474d970263b17016a4ff
- Service: https://services3.arcgis.com/FvqmbdgeOdN6wKrI/arcgis/rest/services/School_Meal_Locations_Public/FeatureServer
- Layer: `SchoolMeal_Locations` (`esriGeometryPoint`)
- Owner: `pittsfieldgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
