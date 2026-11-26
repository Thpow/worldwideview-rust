# Housing Demographics in the 2010 Census — State

WorldWideView Rust data-source package for `arcgis.936481805c2d.l0`.

ArcGIS FeatureServer layer 'State' from 'Housing Demographics in the 2010 Census'. This feature layer contains demographics about housing in the U.S. as reported by the U.S. Census Bureau. The data is provided for state, county, tract, and block group geographies.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=936481805c2d4639ac727938b32d8ec3
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/US_Census_Housing/FeatureServer
- Layer: `State` (`esriGeometryPolygon`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
