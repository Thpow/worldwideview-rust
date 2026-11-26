# Humanitarian aid distribution routes — Humanitarian land and sea routes

WorldWideView Rust data-source package for `arcgis.462b4105ef65.l0`.

ArcGIS FeatureServer layer 'Humanitarian land and sea routes' from 'Humanitarian aid distribution routes: land/sea'. This layer includes the UN World Food Programme's primary land and sea routes for humanitarian aid delivery. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=462b4105ef654fe18a50451e41c8e76d
- Service: https://services.arcgis.com/nzS0F0zdNLvs7nc8/arcgis/rest/services/Humanitarian_land_and_sea_routes/FeatureServer
- Layer: `Humanitarian land and sea routes` (`esriGeometryPolyline`)
- Owner: `StoryMaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
