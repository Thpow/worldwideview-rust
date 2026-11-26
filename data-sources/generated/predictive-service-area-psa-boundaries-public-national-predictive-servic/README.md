# Predictive Service Area  (PSA) Boundaries Public: National_Predictive_Service_Areas

WorldWideView Rust data-source package for `arcgis.45ff876436e3.l0`.

ArcGIS FeatureServer layer 'National_Predictive_Service_Areas' from 'Predictive Service Area  (PSA) Boundaries Public'. Polygon boundaries depicting Predictive Service Area (PSA) boundaries within the USA including the lower 48 states, Alaska, and Puerto Rico. The intended use of data is wildland fire weather decision support, and resource allocation and prioritization. Polygons have been dissolved to multi-part polygons.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=45ff876436e34182aee63f3ac352fb8b
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/DMP_Predictive_Service_Area__PSA_Boundaries_Public/FeatureServer
- Layer: `National_Predictive_Service_Areas` (`esriGeometryPolygon`)
- Owner: `DMP_Authoritative`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
