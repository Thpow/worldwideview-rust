# Storm Events 2021 Final

WorldWideView Rust data-source package for `arcgis.88cc0d5e55f3.l0`.

ArcGIS FeatureServer layer 'Storm_Events_2021_Final' from 'NOAA USA Storm Events Database 1950-2025'. Database of all severe weather reported to the National Weather Service for the United States from January 1950 to September 2025.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=88cc0d5e55f343c28739af1a091dfc91
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/NOAA_Storm_Events_Database_1950-2021_v2/FeatureServer
- Layer: `Storm_Events_2021_Final` (`esriGeometryPoint`)
- Owner: `dpisut_content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
