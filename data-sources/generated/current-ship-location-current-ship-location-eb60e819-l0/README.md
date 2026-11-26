# Current Ship Location

WorldWideView Rust data-source package for `arcgis.eb60e8194346.l0`.

ArcGIS FeatureServer layer 'current_ship_location' from 'Current Ship Location'. A layer that has the ships we are tracking and their current location

- ArcGIS item: https://www.arcgis.com/home/item.html?id=eb60e819434642d49e9fe2ad9fb6ee21
- Service: https://services6.arcgis.com/CKfqlOgm9mRtodtq/arcgis/rest/services/Current_Ship_Location/FeatureServer
- Layer: `current_ship_location` (`esriGeometryPoint`)
- Owner: `tjones_esplogistics`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
