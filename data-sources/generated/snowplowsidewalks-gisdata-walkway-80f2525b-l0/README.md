# Snow Plow Sidewalks — Gisdata.Walkway

WorldWideView Rust data-source package for `arcgis.80f2525bcb4e.l0`.

ArcGIS FeatureServer layer 'GISDATA.WALKWAY' from 'SnowPlowSidewalks'. Sidewalk snow plow routes for Snow Plow Tracker application.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=80f2525bcb4e4ec2aa980c9842f75ed6
- Service: https://services1.arcgis.com/5GRYvurYYUwAecLQ/arcgis/rest/services/SnowPlowSidewalks/FeatureServer
- Layer: `GISDATA.WALKWAY` (`esriGeometryPolyline`)
- Owner: `kingstonarcgisadmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
