# Base Map — Main Streams

WorldWideView Rust data-source package for `arcgis.019d6b8ff163.l0`.

ArcGIS FeatureServer layer 'Main Streams' from 'Base_Map'. Base Map for Pickaway County, basic boundary data for the county that includes, main streams, roads, RR, jurd boundaries, etc. 11-25-2026

- ArcGIS item: https://www.arcgis.com/home/item.html?id=019d6b8ff163495080792f2474316ea7
- Service: https://services6.arcgis.com/FhJ42byMw3LmPYCN/arcgis/rest/services/Base_Map/FeatureServer
- Layer: `Main Streams` (`esriGeometryPolyline`)
- Owner: `jgillow@pickaway.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
