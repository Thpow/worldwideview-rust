# USA Wildfire Hazard Potential with Demographics — State

WorldWideView Rust data-source package for `arcgis.ce92e9a37f27.l0`.

ArcGIS FeatureServer layer 'State' from 'USA Wildfire Hazard Potential with Demographics'. This layer contains wildfire hazard potential (WHP) data for 2020 for the U.S. aggregated from states to block groups and 50 km hex bins then enriched with demographic data. The data is from the USDA Forest Service Fire Modeling Institute and provides an index of WHP at a 270 meter resolution.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ce92e9a37f27439082476c369e2f4254
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/USA_Wildfire_Hazard_Potential/FeatureServer
- Layer: `State` (`esriGeometryPolygon`)
- Owner: `jim_content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
