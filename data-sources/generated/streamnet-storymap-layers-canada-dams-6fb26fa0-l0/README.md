# StreamNet StoryMap Layers — Canada Dams

WorldWideView Rust data-source package for `arcgis.6fb26fa08a02.l0`.

ArcGIS FeatureServer layer 'Canada_Dams' from 'StreamNet StoryMap Layers'. Shows major rivers and Dams in Columbia River Basin along with points for StreamNet Agencies.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6fb26fa08a024b2a92b551912b8ec04f
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/Rivers/FeatureServer
- Layer: `Canada_Dams` (`esriGeometryPoint`)
- Owner: `ODFW_AGO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
