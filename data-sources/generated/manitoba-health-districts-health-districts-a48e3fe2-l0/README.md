# Manitoba Health Districts: Health_Districts

WorldWideView Rust data-source package for `arcgis.a48e3fe291a5.l0`.

ArcGIS FeatureServer layer 'Health_Districts' from 'Manitoba Health Districts'. RHA Districts are geographic areas that are used to define populations and catchment areas for the administration and delivery of health services. This file provides RHA district boundaries for cartographic and analytical purposes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a48e3fe291a541de867471d8530db204
- Service: https://services.arcgis.com/mMUesHYPkXjaFGfS/arcgis/rest/services/Health_Districts/FeatureServer
- Layer: `Health_Districts` (`esriGeometryPolygon`)
- Owner: `Manitoba_Government`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
