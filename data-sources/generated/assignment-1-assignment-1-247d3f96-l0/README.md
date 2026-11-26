# Assignment 1

WorldWideView Rust data-source package for `arcgis.247d3f96a8dc.l0`.

ArcGIS FeatureServer layer 'Assignment_1' from 'Assignment 1'. All shooting-related occurrences reported to the Toronto Police Service (TPS) in the last 10 years, between 2013 to 2022.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=247d3f96a8dc4a7c8af089301ce60913
- Service: https://services1.arcgis.com/yFGHRCyBneULM8ci/arcgis/rest/services/Assignment_1/FeatureServer
- Layer: `Assignment_1` (`esriGeometryPoint`)
- Owner: `khal0172_PS23F`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
