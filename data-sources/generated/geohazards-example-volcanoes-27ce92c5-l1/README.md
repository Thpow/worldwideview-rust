# Geohazards — Example Volcanoes

WorldWideView Rust data-source package for `arcgis.27ce92c5b6ca.l1`.

ArcGIS FeatureServer layer 'Example Volcanoes' from 'Geohazards'. This is a teaching resource for Geohazards

- ArcGIS item: https://www.arcgis.com/home/item.html?id=27ce92c5b6ca4040b1a6d51e2d72697c
- Service: https://services3.arcgis.com/zAmy2uQQIuJsmD8h/arcgis/rest/services/Geohazards/FeatureServer
- Layer: `Example Volcanoes` (`esriGeometryPoint`)
- Owner: `NewcastleUniversity`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
