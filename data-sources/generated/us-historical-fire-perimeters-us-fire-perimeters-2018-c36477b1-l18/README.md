# US Historical Fire Perimeters — US Fire Perimeters 2018

WorldWideView Rust data-source package for `arcgis.c36477b16ab1.l18`.

ArcGIS FeatureServer layer 'US_Fire_Perimeters_2018' from 'US Historical Fire Perimeters'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c36477b16ab141938617bacf84f30d1b
- Service: https://services.arcgis.com/AgwDJMQH12AGieWa/arcgis/rest/services/US_Historical_Fire_Perimeters_WFL1/FeatureServer
- Layer: `US_Fire_Perimeters_2018` (`esriGeometryPolygon`)
- Owner: `ralouta.aiddev`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
