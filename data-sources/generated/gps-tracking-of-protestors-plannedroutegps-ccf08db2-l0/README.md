# GPS Tracking Of Protestors — Planned Route GPS

WorldWideView Rust data-source package for `arcgis.ccf08db2070f.l0`.

ArcGIS FeatureServer layer 'PlannedRouteGPS' from 'GPS_Tracking_Of_Protestors'. This layer simulates GPS tracks of protestors along a protest route. To be used with GeoEvent extension for Civil Disorder Platform Story.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ccf08db2070f4f6abc0ef5856f4cb028
- Service: https://services1.arcgis.com/fGahaSQSAcHXfi8G/arcgis/rest/services/GPS_Tracking_Of_Protestors/FeatureServer
- Layer: `PlannedRouteGPS` (`esriGeometryPoint`)
- Owner: `AdminModelLE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
