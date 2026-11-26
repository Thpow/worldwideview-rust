# Age and Gender Demographics in the 2010 Census — State

WorldWideView Rust data-source package for `arcgis.306a3cf93cc5.l0`.

ArcGIS FeatureServer layer 'State' from 'Age and Gender Demographics in the 2010 Census'. This feature layer, utilizing data from the U.S. Census Bureau, displays 2010 demographics about age and gender in the U.S. for state, county, tract, and block group geographies.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=306a3cf93cc543a996d0582918b09268
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/US_Census_Age_Gender/FeatureServer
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
