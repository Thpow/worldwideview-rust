# Places — PlacePoints

WorldWideView Rust data-source package for `arcgis.8eca98503946.l0`.

ArcGIS FeatureServer layer 'PlacePoints' from 'PLACES: Local Data for Better Health 2018'. This service provides the Centers for Disease Control and Prevention (CDC) model-based estimates for 27 chronic disease related measures at county, place, census tract, and ZCTA levels.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8eca985039464f4d83467b8f6aeb1320
- Service: https://services3.arcgis.com/ZvidGQkLaDJxRSJ2/arcgis/rest/services/CDC_PLACES_2018/FeatureServer
- Layer: `PlacePoints` (`esriGeometryPoint`)
- Owner: `data_cdc_places`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
