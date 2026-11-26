# SnowPlow RouteAreas — PlowAreas

WorldWideView Rust data-source package for `arcgis.801ebb7b7c84.l0`.

ArcGIS FeatureServer layer 'PlowAreas' from 'SnowPlow_RouteAreas'. This map is for updating the plow areas 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=801ebb7b7c84470295e004ff5fc66665
- Service: https://services7.arcgis.com/NURlY7V8UHl6XumF/arcgis/rest/services/SnowPlow_RouteAreas/FeatureServer
- Layer: `PlowAreas` (`esriGeometryPolygon`)
- Owner: `BC_014`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
