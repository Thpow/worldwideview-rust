# King County Lake Monitoring Buoys — Lake Buoys for Meteorological Monitoring

WorldWideView Rust data-source package for `arcgis.0d32d0c5c3f3.l0`.

ArcGIS FeatureServer layer 'Lake Buoys for Meteorological Monitoring' from 'King County Lake Monitoring Buoys'. The dataset has lake buoy locations used for monitoring lake data in King County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0d32d0c5c3f344309f4516d085fd7981
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/LAKE_BUOY_POINT_2472/FeatureServer
- Layer: `Lake Buoys for Meteorological Monitoring` (`esriGeometryPoint`)
- Owner: `KingCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
