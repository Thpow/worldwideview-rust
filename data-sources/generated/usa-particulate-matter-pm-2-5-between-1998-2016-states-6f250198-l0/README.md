# USA Particulate Matter (PM) 2.5 between 1998-2016: States

WorldWideView Rust data-source package for `arcgis.6f250198d8e4.l0`.

ArcGIS FeatureServer layer 'States' from 'USA Particulate Matter (PM) 2.5 between 1998-2016'. This layer contains particulate matter 2.5 (PM 2.5) air quality data for the US between 1998 and 2016 based on NASA SEDAC gridded data. The data is aggregated to states, counties, 116th congressional districts, and 50km hex bins.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6f250198d8e4461db70a1b5f055172fb
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/USA_PM25_1998_to_2016/FeatureServer
- Layer: `States` (`esriGeometryPolygon`)
- Owner: `lisa_berry`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
