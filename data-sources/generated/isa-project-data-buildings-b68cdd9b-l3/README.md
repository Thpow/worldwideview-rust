# ISA Project Data — Buildings

WorldWideView Rust data-source package for `arcgis.b68cdd9b888b.l3`.

ArcGIS FeatureServer layer 'Buildings' from 'ISA_Project_Data'. Proposed project shapefiles for the Iron Range- St. Louis County- Arrowhead 345 kV Transmission Project

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b68cdd9b888b4aec98bcbf17acca3cd1
- Service: https://services1.arcgis.com/yfalcTIlueMdl9fz/arcgis/rest/services/ISA_Project_Data/FeatureServer
- Layer: `Buildings` (`esriGeometryPoint`)
- Owner: `emily.johnson1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
