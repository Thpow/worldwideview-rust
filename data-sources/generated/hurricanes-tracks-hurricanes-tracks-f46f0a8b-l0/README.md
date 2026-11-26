# Hurricanes Tracks

WorldWideView Rust data-source package for `arcgis.f46f0a8ba872.l0`.

ArcGIS FeatureServer layer 'Hurricanes_Tracks' from 'Hurricanes_Tracks'. The hurricane tracks data is merged by two data sources - NHC best track(2009-2017) and IBTrACS (1851-2008).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f46f0a8ba8724fea8813865b201d7d61
- Service: https://services2.arcgis.com/LYMgRMwHfrWWEg3s/arcgis/rest/services/Hurricanes_Tracks/FeatureServer
- Layer: `Hurricanes_Tracks` (`esriGeometryPolyline`)
- Owner: `harcuser`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
