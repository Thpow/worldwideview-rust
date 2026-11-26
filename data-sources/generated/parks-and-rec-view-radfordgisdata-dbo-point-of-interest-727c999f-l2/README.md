# Parks and Rec view

WorldWideView Rust data-source package for `arcgis.727c999f33c6.l2`.

ArcGIS FeatureServer layer 'RadfordGISData.DBO.Point_Of_Interest' from 'Parks_and_Rec_view'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=727c999f33c643dfa83974e137fa3e75
- Service: https://services2.arcgis.com/uBVNRnvxMutOfx4V/arcgis/rest/services/Parks_and_Rec_view/FeatureServer
- Layer: `RadfordGISData.DBO.Point_Of_Interest` (`esriGeometryPoint`)
- Owner: `SHensley_gis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
