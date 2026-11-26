# Soil Survey Manitoba — Soil Survey MB

WorldWideView Rust data-source package for `arcgis.45fe2e7537ce.l0`.

ArcGIS FeatureServer layer 'Soil_Survey_MB' from 'Soil Survey Manitoba'. This dataset contains Manitoba Agriculture soil survey data at various scales ranging from highly detailed to broader reconnaissance level information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=45fe2e7537ce499bbfe90c15cca2f6f4
- Service: https://services.arcgis.com/mMUesHYPkXjaFGfS/arcgis/rest/services/Soil_Survey_MB/FeatureServer
- Layer: `Soil_Survey_MB` (`esriGeometryPolygon`)
- Owner: `Manitoba_Government`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
