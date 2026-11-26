# PolarBear Final Project — Canadian Arctic Communities Population

WorldWideView Rust data-source package for `arcgis.f3831ab93628.l0`.

ArcGIS FeatureServer layer 'Canadian Arctic Communities Population' from 'PolarBear Final Project_WFL1'. This map includes the data on sea ice change in Arctic from 2006 to 2022 (winter time and summer time). It also includes the polar bear population trend estimation, as well as Canadian Arctic community population.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f3831ab9362842318f908cdda1642acb
- Service: https://services1.arcgis.com/jOKMO9vKmc98J4JC/arcgis/rest/services/PolarBear_Final_Project_WFL1/FeatureServer
- Layer: `Canadian Arctic Communities Population` (`esriGeometryPolygon`)
- Owner: `jasminez@middlebury.edu_middlebury`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
