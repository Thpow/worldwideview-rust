# Snow Plow Routes shp

WorldWideView Rust data-source package for `arcgis.34e8a21135e6.l0`.

ArcGIS FeatureServer layer 'Snow_Plow_Routes_shp' from 'Snow Plow Routes_shp'. Developed to geocode specific address locations, build upon road classification, link to external databases within Transportation and Works Department and provide fire and safety address matching for emergency calls.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=34e8a21135e64567a131d7afd9b005cf
- Service: https://services7.arcgis.com/H9DyU85EnErZGhsY/arcgis/rest/services/Snow_Plow_Routes_shp/FeatureServer
- Layer: `Snow_Plow_Routes_shp` (`esriGeometryPolyline`)
- Owner: `mvos_Georgina`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
