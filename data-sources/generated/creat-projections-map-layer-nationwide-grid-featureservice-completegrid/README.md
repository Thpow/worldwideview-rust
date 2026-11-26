# CREAT Projections Map Layer — Complete Grid

WorldWideView Rust data-source package for `arcgis.bdb42da4cd49.l0`.

ArcGIS FeatureServer layer 'CompleteGrid' from 'CREAT Projections Map Layer: Nationwide_Grid_FeatureService'. This grid contains the values for all climate variables used in the Climate Scenarios Projection CREAT, with the exception of temperature station information. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bdb42da4cd4942f3898708da889c4f58
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/Nationwide_Grid_FeatureService/FeatureServer
- Layer: `CompleteGrid` (`esriGeometryPolygon`)
- Owner: `ggray_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
