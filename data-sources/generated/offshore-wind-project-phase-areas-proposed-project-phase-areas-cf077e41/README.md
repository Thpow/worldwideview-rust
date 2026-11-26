# Offshore Wind - Project Phase Areas (Proposed) — Project Phase Areas

WorldWideView Rust data-source package for `arcgis.cf077e413904.l0`.

ArcGIS FeatureServer layer 'Project Phase Areas' from 'Offshore Wind - Project Phase Areas (Proposed)'. Area within the existing lease where one or more wind energy projects are being planned for development. The full extent of where development activities are likely to occur for each project. Also known as the "Project Build Area", "Wind Farm Area", and "Wind Development Area". Until construction is started, all areas are subject to change.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cf077e4139044ab9b038aefcb3165162
- Service: https://services7.arcgis.com/G5Ma95RzqJRPKsWL/arcgis/rest/services/Offshore_Wind_Proposed_Projects_Phase_Areas/FeatureServer
- Layer: `Project Phase Areas` (`esriGeometryPolygon`)
- Owner: `BOEM_GeoSEAS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
