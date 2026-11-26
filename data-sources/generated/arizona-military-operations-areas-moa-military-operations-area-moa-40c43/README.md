# Arizona Military Operations Areas (MOA) — Military Operations Area (MOA)

WorldWideView Rust data-source package for `arcgis.40c43d73b1a9.l0`.

ArcGIS FeatureServer layer 'Military Operations Area (MOA)' from 'Arizona Military Operations Areas (MOA)'. This data set represents Military Operations Areas (MOAs) in Arizona, which serve as special use airspace that allows for safe and effective military training while informing and protecting other airspace users from potential conflicts with military operations. It is maintained by ASLD and is updated as needed.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=40c43d73b1a94c62a7d4aa294afd6b24
- Service: https://services6.arcgis.com/clPWQMwZfdWn4MQZ/arcgis/rest/services/Military_Operations_Area/FeatureServer
- Layer: `Military Operations Area (MOA)` (`esriGeometryPolygon`)
- Owner: `data_azgeo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
