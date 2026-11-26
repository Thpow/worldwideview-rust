# IR Housing50 Perc Plus

WorldWideView Rust data-source package for `arcgis.7b3f3d01dd34.l0`.

ArcGIS FeatureServer layer 'IRHousing50PercPlus' from 'IRHousing50PercPlus'. Block groups with 50% or more IR housing (of total housing units). 2023 IR data + 2022 ACS data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7b3f3d01dd344cb58827e21dd66fa0e1
- Service: https://services.arcgis.com/sFnw0xNflSi8J0uh/arcgis/rest/services/IRHousing50PercPlus/FeatureServer
- Layer: `IRHousing50PercPlus` (`esriGeometryPolygon`)
- Owner: `137102_boston`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
