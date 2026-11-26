# RiskMap Mapping Needs Explorer — FEMA Regions

WorldWideView Rust data-source package for `arcgis.bfff3d77063e.l1`.

ArcGIS FeatureServer layer 'FEMA Regions' from 'RiskMap Mapping Needs Explorer_WFL1'. Data to support assessment of RiskMAP mapping needs and prioritization

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bfff3d77063e4a93a563ca0725dbdded
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/RiskMap_Mapping_Needs_Explorer_WFL1_NEW/FeatureServer
- Layer: `FEMA Regions` (`esriGeometryPolygon`)
- Owner: `FEMA_HQ_FIMA_RMD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
