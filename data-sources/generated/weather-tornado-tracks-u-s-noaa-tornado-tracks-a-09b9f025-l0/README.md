# Weather - Tornado Tracks U.S. (NOAA) — Tornado Tracks A

WorldWideView Rust data-source package for `arcgis.09b9f025a7c5.l0`.

ArcGIS FeatureServer layer 'Tornado_Tracks_A' from 'Weather - Tornado Tracks U.S. (NOAA)'. This feature layer, utilizing data from the National Oceanic and Atmospheric Administration, displays tornadoes in the United States, Puerto Rico and U.S. Virgin Islands.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=09b9f025a7c540e4892adedd85e8dda8
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Tornado_Tracks_1950_2017_1/FeatureServer
- Layer: `Tornado_Tracks_A` (`esriGeometryPolyline`)
- Owner: `HSEMA_PPD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
