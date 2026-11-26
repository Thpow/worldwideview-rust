# Crude Oil Trunk Pipelines — CrudeOil Pipelines US EIA

WorldWideView Rust data-source package for `arcgis.bb2aee97117d.l0`.

ArcGIS FeatureServer layer 'CrudeOil_Pipelines_US_EIA' from 'Crude Oil Trunk Pipelines'. This feature layer, utilizing data from the Energy Information Administration, portrays crude oil trunk pipelines and selected intrastate pipelines within the United States. This layer is checked monthly for updates 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bb2aee97117d403ea63bcfe6be4a12c8
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Crude_Oil_Trunk_Pipelines_1/FeatureServer
- Layer: `CrudeOil_Pipelines_US_EIA` (`esriGeometryPolyline`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
