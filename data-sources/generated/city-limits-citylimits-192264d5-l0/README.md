# City Limits (Lee County FLGIS)

WorldWideView Rust data-source package for `arcgis.192264d58398.l0`.

ArcGIS FeatureServer layer 'CityLimits' from 'City Limits'. The incorporated areas (municipalities) of Lee County, Florida

- ArcGIS item: https://www.arcgis.com/home/item.html?id=192264d583984b859c6c8151c017042c
- Service: https://services2.arcgis.com/LvWGAAhHwbCJ2GMP/arcgis/rest/services/CityLimits/FeatureServer
- Layer: `CityLimits` (`esriGeometryPolygon`)
- Owner: `LeeCountyFLGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
