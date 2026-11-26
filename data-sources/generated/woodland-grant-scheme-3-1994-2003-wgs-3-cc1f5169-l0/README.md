# WGS 3

WorldWideView Rust data-source package for `arcgis.cc1f51699439.l0`.

ArcGIS FeatureServer layer 'WGS_3' from 'Woodland Grant Scheme 3 1994-2003'. The Woodland Grant Scheme provided incentives for people to create and manage woodlands on sites all over Great Britain. WGS3 was launched during September 1994 and was closed for new applications in Scotland in February 2003.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cc1f51699439430c968a507eaf9acca7
- Service: https://services9.arcgis.com/RCPJF8Z8BrfjscvL/arcgis/rest/services/Woodland_Grant_Scheme_3_1994_2003/FeatureServer
- Layer: `WGS_3` (`esriGeometryPolygon`)
- Owner: `Scottish.Forestry`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
