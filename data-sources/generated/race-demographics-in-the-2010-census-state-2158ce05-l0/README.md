# Race Demographics in the 2010 Census — State

WorldWideView Rust data-source package for `arcgis.2158ce05955d.l0`.

ArcGIS FeatureServer layer 'State' from 'Race Demographics in the 2010 Census'. This feature layer, utilizing data from the U.S. Census Bureau (USCB), contains demographics about race and ethnicity in the 2010 U.S. Census. The data is provided for state, county, tract, and block group geographies.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2158ce05955d4c529636b9fa0943193f
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/US_Census_Race/FeatureServer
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
