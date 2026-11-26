# Soils — Landslides (EnGeo 2011)

WorldWideView Rust data-source package for `arcgis.7f90768618d7.l1`.

ArcGIS FeatureServer layer 'Landslides (EnGeo 2011)' from 'Soils'. Soil and Landslide Data for the Dangermond Preserve (2017 and 2011 surveys).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7f90768618d7408a8c3ef56dfc9eb74b
- Service: https://services.arcgis.com/F7DSX1DSNSiWmOqh/arcgis/rest/services/GEOLOGY_1/FeatureServer
- Layer: `Landslides (EnGeo 2011)` (`esriGeometryPolygon`)
- Owner: `dangermond_preserve@tnc.org_TNC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
