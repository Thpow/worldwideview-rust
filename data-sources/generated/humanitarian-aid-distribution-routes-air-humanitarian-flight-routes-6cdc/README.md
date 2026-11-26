# Humanitarian aid distribution routes — Humanitarian flight routes

WorldWideView Rust data-source package for `arcgis.6cdc14593b7b.l0`.

ArcGIS FeatureServer layer 'Humanitarian flight routes' from 'Humanitarian aid distribution routes: air'. This layer includes the primary flight routes for humanitarian aid delivery, including transit to and from major protection of civilian (PoC) sites.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6cdc14593b7b423a8b7e5db126470f93
- Service: https://services.arcgis.com/nzS0F0zdNLvs7nc8/arcgis/rest/services/Humanitarian_flight_routes/FeatureServer
- Layer: `Humanitarian flight routes` (`esriGeometryPolyline`)
- Owner: `StoryMaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
