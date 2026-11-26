# Trackline Geophysical Data - Ship Tracks — all survey types

WorldWideView Rust data-source package for `arcgis.75fd559ea72f.l0`.

ArcGIS FeatureServer layer 'all_survey_types' from 'Trackline Geophysical Data - Ship Tracks'. Ship tracks for marine geophysical surveys archived at NOAA's National Centers for Environmental Information (NCEI).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=75fd559ea72f4b6e8507a4883ba7473a
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/trackline_geophysics/FeatureServer
- Layer: `all_survey_types` (`esriGeometryPolyline`)
- Owner: `ncei_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
