# Maryland NuclearEPZs — Nuclear Power Plants

WorldWideView Rust data-source package for `arcgis.d333435fb7c9.l0`.

ArcGIS FeatureServer layer 'Nuclear Power Plants' from 'Maryland_NuclearEPZs'. Emergency Planning Zones for Ingestion and Plume Exposure Pathways with potential impact to Maryland.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d333435fb7c94a96937e4ad3b77571d9
- Service: https://services.arcgis.com/njFNhDsUCentVYJW/arcgis/rest/services/Maryland_NuclearEPZs/FeatureServer
- Layer: `Nuclear Power Plants` (`esriGeometryPoint`)
- Owner: `GIS.MDEM@maryland.gov_maryland`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
