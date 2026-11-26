# NAVFACData — Military Flight Corridor Centerline

WorldWideView Rust data-source package for `arcgis.d5beb359eebe.l0`.

ArcGIS FeatureServer layer 'MilitaryFlightCorridorCenterline' from 'NAVFACData'. NAVFAC information provided 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d5beb359eebe4d1d8011b1a095cadd6c
- Service: https://services.arcgis.com/3cDaASn8aoVfZbmy/arcgis/rest/services/NAVFACData/FeatureServer
- Layer: `MilitaryFlightCorridorCenterline` (`esriGeometryPolyline`)
- Owner: `dolague@IID.com_IID`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
