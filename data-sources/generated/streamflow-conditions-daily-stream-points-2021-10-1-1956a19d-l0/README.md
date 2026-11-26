# Streamflow Conditions, Daily — stream points 2021 10 1

WorldWideView Rust data-source package for `arcgis.1956a19d0065.l0`.

ArcGIS FeatureServer layer 'stream_points_2021_10_1' from 'Streamflow Conditions, Daily'. This is a component of the Creating Resilient Water Utilities Streamflow Projections Map, which provides projections of changes in streamflow through U.S. streams and rivers under multiple scenarios of changes in temperature and precipitation.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1956a19d0065456ebea6f72a8e01fd80
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/stream_points_2021_10_1/FeatureServer
- Layer: `stream_points_2021_10_1` (`esriGeometryPoint`)
- Owner: `ggray_EPA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
