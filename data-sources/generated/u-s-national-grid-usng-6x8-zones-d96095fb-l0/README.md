# U.S. National Grid — USNG 6x8 Zones

WorldWideView Rust data-source package for `arcgis.d96095fb6378.l0`.

ArcGIS FeatureServer layer 'USNG 6x8 Zones' from 'U.S. National Grid'. This feature layer, utilizing data from the Federal Geographic Data Committee, displays the U.S. National Grid. It provides a nationally consistent grid reference system. This layer is checked annually for updates. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d96095fb637846889fb0e46ce69e3967
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/US_National_Grid_HFL_V/FeatureServer
- Layer: `USNG 6x8 Zones` (`esriGeometryPolygon`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
