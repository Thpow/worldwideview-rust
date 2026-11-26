# Buoy Locations and Status for Thunder Bay National Marine Sanctuary

WorldWideView Rust data-source package for `arcgis.308dbe37d1fb.l0`.

ArcGIS FeatureServer layer 'arcgisOnline_BuoysOnly_Update20231114' from 'Buoy Locations and Status for Thunder Bay National Marine Sanctuary'. Feature Layer containing locations and status of shipwreck mooring buoys in the Thunder Bay National Marine Sanctuary as of September 18, 2025.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=308dbe37d1fb41eca66e2dd9ff91d6b6
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/arcgisOnline_BuoysOnly_Update20230703/FeatureServer
- Layer: `arcgisOnline_BuoysOnly_Update20231114` (`esriGeometryPoint`)
- Owner: `cassandra.sadler_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
