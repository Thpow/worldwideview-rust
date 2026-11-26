# Coral Reefs

WorldWideView Rust data-source package for `arcgis.393e0c82c90a.l0`.

ArcGIS FeatureServer layer 'Coral_Reefs' from 'Coral_Reefs'. Layer contains instructions for NC NRCS employees to conduct Coral Reefs searches using the NC Division Marine Fisheries Artificial Reef mapping tool (2019). This data was published to assist USDA-NRCS in making resource management decisions through the use of GIS.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=393e0c82c90a4ca19b1f50f477219dfa
- Service: https://services.arcgis.com/SXbDpmb7xQkk44JV/arcgis/rest/services/Coral_Reefs/FeatureServer
- Layer: `Coral_Reefs` (`esriGeometryPolygon`)
- Owner: `Ryan.Janway_nrcs`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
