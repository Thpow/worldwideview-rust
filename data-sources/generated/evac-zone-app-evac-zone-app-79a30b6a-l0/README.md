# evac_zone_app: evac_zone_app

WorldWideView Rust data-source package for `arcgis.79a30b6a5d97.l0`.

ArcGIS FeatureServer layer 'evac_zone_app' from 'evac_zone_app'. This layer depicts the hurricane evacuation zones for St. Johns County, Florida. It is used for the My Evacuation Zone Locator application.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=79a30b6a5d97468caca4f518a8b588cb
- Service: https://services1.arcgis.com/t2yugAJW83eUIFui/arcgis/rest/services/evac_zone_app/FeatureServer
- Layer: `evac_zone_app` (`esriGeometryPolygon`)
- Owner: `StJohnsCountyGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
