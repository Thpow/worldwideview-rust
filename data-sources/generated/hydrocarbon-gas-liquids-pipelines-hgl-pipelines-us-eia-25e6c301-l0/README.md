# Hydrocarbon Gas Liquids Pipelines — HGL Pipelines US EIA

WorldWideView Rust data-source package for `arcgis.25e6c3018097.l0`.

ArcGIS FeatureServer layer 'HGL_Pipelines_US_EIA' from 'Hydrocarbon Gas Liquids Pipelines'. This feature layer, utilizing data from the Energy Information Administration, displays the major hydrocarbon gas liquids pipelines in North America. This layer is checked monthly for updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=25e6c30180974dada0dca74ba33fd558
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Hydrocarbon_Gas_Liquids_Pipelines_1/FeatureServer
- Layer: `HGL_Pipelines_US_EIA` (`esriGeometryPolyline`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
