# Global Particulate Matter (PM) 2.5 between 1998-2016: Country

WorldWideView Rust data-source package for `arcgis.01a55265757f.l0`.

ArcGIS FeatureServer layer 'Country' from 'Global Particulate Matter (PM) 2.5 between 1998-2016'. This layer contains particulate matter 2.5 (PM 2.5) air quality data globally between 1998 and 2016 based on NASA SEDAC gridded data. The data is aggregated to countries, administrative 1 boundaries, and 50 km hex bins.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=01a55265757f402a8c4a3eaa2845cd0c
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/Global_Air_Quality_NASA_SEDAC_PM25/FeatureServer
- Layer: `Country` (`esriGeometryPolygon`)
- Owner: `lisa_berry`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
