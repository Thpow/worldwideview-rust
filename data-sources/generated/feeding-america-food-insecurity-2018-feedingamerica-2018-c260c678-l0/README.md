# Feeding America Food Insecurity 2018 — Feeding America 2018

WorldWideView Rust data-source package for `arcgis.c260c6787e09.l0`.

ArcGIS FeatureServer layer 'FeedingAmerica_2018' from 'Feeding_America_Food_Insecurity_2018'. Food insecurity data by county from the annual Map The Meal Gap study by Feeding America. This feature layer includes data for 2018.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c260c6787e09449ab7038d7006488a85
- Service: https://services5.arcgis.com/0HvWfm6i99NZFHqu/arcgis/rest/services/FeedingAmerica_2018/FeatureServer
- Layer: `FeedingAmerica_2018` (`esriGeometryPolygon`)
- Owner: `ed.amrhein-tr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
