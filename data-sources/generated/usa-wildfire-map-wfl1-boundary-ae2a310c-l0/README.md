# USA Wildfire Map — Boundary

WorldWideView Rust data-source package for `arcgis.ae2a310cb7b8.l0`.

ArcGIS FeatureServer layer 'Boundary' from 'USA Wildfire Map_WFL1'. This map contains the most current, up-to-date wildfire and weather layers. Use this map to explore current wildfires, thermal hotspots, wind direction, wind...

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ae2a310cb7b84432b6c318f1ec24bf07
- Service: https://services6.arcgis.com/24GovU05tT2VUptm/arcgis/rest/services/USA_Wildfire_Map_WFL1/FeatureServer
- Layer: `Boundary` (`esriGeometryPolygon`)
- Owner: `emily_24`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
