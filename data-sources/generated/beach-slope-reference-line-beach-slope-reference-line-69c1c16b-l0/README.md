# Beach Slope Reference Line

WorldWideView Rust data-source package for `arcgis.69c1c16ba7c8.l0`.

ArcGIS FeatureServer layer 'Beach Slope Reference Line' from 'Beach Slope Reference Line'. This state-defined shoreline line feature has been attributed with the attributes necessary for using the NOAA Nearshore Habitat Conservation Calculator. The line includes shoretype and the marine sub-basin as developed for conservation offsets by the Puget Sound Partnership. The line also defines the interpolated elevation in NAVD88 meters and fee

- ArcGIS item: https://www.arcgis.com/home/item.html?id=69c1c16ba7c8473d890e9eaed9fc6d4f
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Beach_Slope_Reference_Line/FeatureServer
- Layer: `Beach Slope Reference Line` (`esriGeometryPolyline`)
- Owner: `britta.timpane_padgham_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
