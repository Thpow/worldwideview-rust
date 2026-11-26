# NOAA Storm Events

WorldWideView Rust data-source package for `arcgis.5c112c1f08e5.l0`.

ArcGIS FeatureServer layer 'NOAAStormEvents' from 'NOAA Storm Events Database 1950-2021 (old version)'. This item has been updated. See below. Database of all severe weather reported to the National Weather Service for the United States from 1950-2021.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5c112c1f08e54108b410a67e8a93a07a
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/NOAA_Storm_Events_Database_view/FeatureServer
- Layer: `NOAAStormEvents` (`esriGeometryPoint`)
- Owner: `dpisut_content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
