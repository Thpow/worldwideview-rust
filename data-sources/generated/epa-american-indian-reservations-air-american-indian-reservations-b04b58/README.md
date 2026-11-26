# EPA American Indian Reservations (AIR) — American Indian Reservations

WorldWideView Rust data-source package for `arcgis.b04b580b3e5e.l1`.

ArcGIS FeatureServer layer 'American Indian Reservations' from 'EPA American Indian Reservations (AIR)'. This EPA content item is a part of the Agency's Tribal Boundary Service and depicts American Indian Reservation boundaries provided by the U.S. Census Bureau, Department of Commerce.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b04b580b3e5e40cc8152b14583814073
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/American_Indian_Reservations__DOC___EPA_2023_/FeatureServer
- Layer: `American Indian Reservations` (`esriGeometryPolygon`)
- Owner: `EPA_GEO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
