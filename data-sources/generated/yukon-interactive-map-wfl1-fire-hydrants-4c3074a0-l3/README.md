# Yukon Interactive Map — Fire Hydrants

WorldWideView Rust data-source package for `arcgis.4c3074a08438.l3`.

ArcGIS FeatureServer layer 'Fire Hydrants' from 'Yukon Interactive Map_WFL1'. This is the interactive map that will host the City of Yukon's publicly available map data. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4c3074a08438452da1fea8bd8c3fc2ab
- Service: https://services6.arcgis.com/NCwl4fQ6WBkUVdM1/arcgis/rest/services/Yukon_Interactive_Map_WFL1/FeatureServer
- Layer: `Fire Hydrants` (`esriGeometryPoint`)
- Owner: `cityofyukon`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
