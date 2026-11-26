# Food Deserts

WorldWideView Rust data-source package for `arcgis.56c2a6396747.l0`.

ArcGIS FeatureServer layer 'FoodDeserts' from 'Food Deserts'. Dataset is an overview of food access indicators for low-income and other census tracts using different measures of supermarket accessibility.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=56c2a639674749759216310ed4eef19f
- Service: https://services.arcgis.com/RmCCgQtiZLDCtblq/arcgis/rest/services/Food_Deserts/FeatureServer
- Layer: `FoodDeserts` (`esriGeometryPolygon`)
- Owner: `JCardenas@isd.lacounty.gov_lacounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
