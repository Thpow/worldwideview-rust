# Stormwater Infrastructure ViewOnly — Structure

WorldWideView Rust data-source package for `arcgis.13ae675529f7.l1`.

ArcGIS FeatureServer layer 'Structure' from 'StormwaterInfrastructure_ViewOnly'. Stormwater layers - Structure, pipe opening, pipe, headwall, drainage lines, and drainage. From server. Continuous update. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=13ae675529f748a29b44eccc55d61689
- Service: https://maps2.auburnmaine.gov/arcgis/rest/services/FeatureServices/StormwaterInfrastructure_ViewOnly/FeatureServer
- Layer: `Structure` (`esriGeometryPoint`)
- Owner: `AccessAuburnAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
