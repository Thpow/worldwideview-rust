# Offshore WindFarm Polygons view

WorldWideView Rust data-source package for `arcgis.2b792ae37c45.l0`.

ArcGIS FeatureServer layer 'Operational_Wind_Farms_20220510' from 'Offshore_WindFarm_Polygons_view'. Orsted powerplants and offices from Spacewell Non editable view for orsted.com

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2b792ae37c454d8b9234b03eaa45ef9d
- Service: https://services-eu1.arcgis.com/HLvIsIAKwxOUw6ub/arcgis/rest/services/Offshore_WindFarm_Polygons_view/FeatureServer
- Layer: `Operational_Wind_Farms_20220510` (`esriGeometryPolygon`)
- Owner: `KLABV_orstedeu6`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
