# Transportation Use

WorldWideView Rust data-source package for `arcgis.60472be7fb22.l0`.

ArcGIS FeatureServer layer 'Global OA Airports (1:30,000,000)' from 'Transportation Use'. This service contains information about transportation routes and the means by which people and goods circulate within a geographic region.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=60472be7fb224a248d09d3524317f42d
- Service: https://services1.arcgis.com/cc7nIINtrZ67dyVJ/arcgis/rest/services/Transportation_Use/FeatureServer
- Layer: `Global OA Airports (1:30,000,000)` (`esriGeometryPoint`)
- Owner: `cwt_project`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
