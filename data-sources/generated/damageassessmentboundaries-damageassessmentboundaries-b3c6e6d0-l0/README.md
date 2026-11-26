# Damage Assessment Boundaries

WorldWideView Rust data-source package for `arcgis.b3c6e6d04933.l0`.

ArcGIS FeatureServer layer 'DamageAssessmentBoundaries' from 'DamageAssessmentBoundaries'. Disaster response polygons for the December 11, 2021 tornado.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b3c6e6d04933473b8ded84da8262387c
- Service: https://services5.arcgis.com/o6ioDArHE4is3oSE/arcgis/rest/services/DamageAssessmentBoundaries/FeatureServer
- Layer: `DamageAssessmentBoundaries` (`esriGeometryPolygon`)
- Owner: `quentin.walker@ky.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
