# River Bridges: RiverBridges

WorldWideView Rust data-source package for `arcgis.2e009f7a1449.l0`.

ArcGIS FeatureServer layer 'RiverBridges' from 'River Bridges'. All bridges that cross the Bow River, Elbow River, Fish Creek, Nose Creek, West Nose Creek, Irrigation Canal and the Glenmore Reservoir.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2e009f7a1449413db5a569f5c0a21ddf
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/River_Bridges/FeatureServer
- Layer: `RiverBridges` (`esriGeometryPolygon`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
