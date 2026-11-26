# Precipitation for Idaho; Mean Annual (1961-90) — Average Annual Precipitation

WorldWideView Rust data-source package for `arcgis.c72fb71c1969.l0`.

ArcGIS FeatureServer layer 'Average Annual Precipitation' from 'Precipitation for Idaho; Mean Annual (1961-90)'. These data are intended to serve as a reference for mean annual precipitation for Idaho. No responsibility is assumed by Idaho State Climate Services in the use of these data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c72fb71c196944b7879b59122c675b3e
- Service: https://services.arcgis.com/WLhB60Nqwp4NnHz3/arcgis/rest/services/ppt_id_ics/FeatureServer
- Layer: `Average Annual Precipitation` (`esriGeometryPolygon`)
- Owner: `University_of_Idaho_Library`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
