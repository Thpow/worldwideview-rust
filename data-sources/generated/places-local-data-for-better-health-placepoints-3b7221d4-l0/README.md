# PLACES: Local Data for Better Health: PlacePoints

WorldWideView Rust data-source package for `arcgis.3b7221d4e477.l0`.

ArcGIS FeatureServer layer 'PlacePoints' from 'PLACES: Local Data for Better Health'. PLACES: Local Data for Better Health --- This service provides Centers for Disease Control and Prevention (CDC) model-based estimates for 40 chronic disease and other health related measures at county, place, census tract, and ZCTA levels.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3b7221d4e47740cab9235b839fa55cd7
- Service: https://services3.arcgis.com/ZvidGQkLaDJxRSJ2/arcgis/rest/services/PLACES_LocalData_for_BetterHealth/FeatureServer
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
