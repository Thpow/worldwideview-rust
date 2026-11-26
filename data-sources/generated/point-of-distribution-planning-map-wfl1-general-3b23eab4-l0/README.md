# Point of Distribution Planning Map — General

WorldWideView Rust data-source package for `arcgis.3b23eab4843b.l0`.

ArcGIS FeatureServer layer 'General' from 'Point of Distribution Planning Map_WFL1'. This map was requested by the Fire Department as a part of the Point of Distribution (POD) Plan in the event of a disaster event that would require the County to distribute food, water and ice to our residents.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3b23eab4843b4ba0aff22b15b2c55c33
- Service: https://services2.arcgis.com/xSEULKvB31odt3XQ/arcgis/rest/services/Point_of_Distribution_Planning_Map_WFL1/FeatureServer
- Layer: `General` (`esriGeometryPoint`)
- Owner: `Mary.Martin@accgov.com_AthensClarke`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
