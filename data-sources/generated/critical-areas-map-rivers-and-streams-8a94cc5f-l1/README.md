# Critical Areas Map — Rivers and Streams

WorldWideView Rust data-source package for `arcgis.8a94cc5f28b6.l1`.

ArcGIS FeatureServer layer 'Rivers and Streams' from 'Critical Areas Map'. A map of the critical areas within and around the city of Lake Forest Park. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8a94cc5f28b64ede9f84fa36d78f5abe
- Service: https://services7.arcgis.com/LD3i16TenysvoOyS/arcgis/rest/services/Critical_Areas_Map_WFL1/FeatureServer
- Layer: `Rivers and Streams` (`esriGeometryPolyline`)
- Owner: `gisintern_LFP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
