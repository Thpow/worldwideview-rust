# Historical Hurricane Tracks — Hurricane Tracks B

WorldWideView Rust data-source package for `arcgis.d5555b8358b8.l0`.

ArcGIS FeatureServer layer 'Hurricane_Tracks_B' from 'Historical Hurricane Tracks'. This feature layer, utilizing data from the National Oceanic and Atmospheric Administration, displays hurricane tracks from 1842-2024.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d5555b8358b84c24b97e902ff2d44533
- Service: https://services.arcgis.com/V6ZHFr6zdgNZuVG0/arcgis/rest/services/Historical_Hurricane_Tracks/FeatureServer
- Layer: `Hurricane_Tracks_B` (`esriGeometryPolyline`)
- Owner: `ubatsukh_jsapi`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
