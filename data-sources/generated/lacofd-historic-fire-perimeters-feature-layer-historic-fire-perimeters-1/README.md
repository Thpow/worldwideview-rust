# LACoFD Historic Fire Perimeters ( )

WorldWideView Rust data-source package for `arcgis.19448753fba4.l0`.

ArcGIS FeatureServer layer 'HISTORIC_FIRE_PERIMETERS' from 'LACoFD Historic Fire Perimeters (Feature Layer)'. Historic Fire Perimeters from the Los Angeles County Fire Department. Fire perimeter data exists from 1966 through the previous calendar year.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=19448753fba44fac8c0443887e76078a
- Service: https://services.arcgis.com/RmCCgQtiZLDCtblq/arcgis/rest/services/LACoFD_Historic_Fire_Perimeters/FeatureServer
- Layer: `HISTORIC_FIRE_PERIMETERS` (`esriGeometryPolygon`)
- Owner: `LACoFD_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
