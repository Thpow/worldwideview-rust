# Climate Zones: Climate zones

WorldWideView Rust data-source package for `arcgis.3200c05b1947.l123`.

ArcGIS FeatureServer layer 'Climate zones' from 'Climate Zones'. This layer represents climate zones in Australia.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3200c05b19474e90a035cbc55a952ed4
- Service: https://services-ap1.arcgis.com/ypkPEy1AmwPKGNNv/arcgis/rest/services/abcb_climate_zone_map/FeatureServer
- Layer: `Climate zones` (`esriGeometryPolygon`)
- Owner: `aus_digitalatlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
