# Near Real-Time Bushfire Extents — Location Points

WorldWideView Rust data-source package for `arcgis.8b28109ce26b.l4`.

ArcGIS FeatureServer layer 'Location Points' from 'Near Real-Time Bushfire Extents'. Near real-time bushfire and prescribed burn extents.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8b28109ce26b43b8968a3c9baa608f43
- Service: https://services-ap1.arcgis.com/ypkPEy1AmwPKGNNv/arcgis/rest/services/Near_Real_Time_Bushfire_Boundaries_view/FeatureServer
- Layer: `Location Points` (`esriGeometryPoint`)
- Owner: `aus_digitalatlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
