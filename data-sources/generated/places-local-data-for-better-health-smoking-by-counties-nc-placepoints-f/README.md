# Places — PlacePoints (Brad.Cooper)

WorldWideView Rust data-source package for `arcgis.f2e68434fc21.l0`.

ArcGIS FeatureServer layer 'PlacePoints' from 'PLACES: Local Data for Better Health - Smoking by Counties NC'. PLACES: Local Data for Better Health --- This service provides Centers for Disease Control and Prevention (CDC) model-based estimates for 27 chronic disease related measures at county, place, census tract and ZCTA levels .

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f2e68434fc214e2ea22e04e5b1744bd4
- Service: https://services3.arcgis.com/ZvidGQkLaDJxRSJ2/arcgis/rest/services/PLACES_LocalData_for_BetterHealth/FeatureServer
- Layer: `PlacePoints` (`esriGeometryPoint`)
- Owner: `Brad.Cooper`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
