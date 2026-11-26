# Leon County Property Damage Form - Tornado Incident May 10, 2024 — survey

WorldWideView Rust data-source package for `arcgis.5d85c2045337.l0`.

ArcGIS FeatureServer layer 'survey' from 'Leon County Property Damage Form - Tornado Incident May 10, 2024'. This layer is a hosted view displaying the results from Leon County's Property Damage Form, a public facing crowd source survey. This view has been filtered to display damage resulting from a combined tornado and straight line wind incident that impacted Tallahassee and Leon County on May 10, 2024.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5d85c204533741529cbc4c9a2a24309a
- Service: https://services.arcgis.com/ptvDyBs1KkcwzQNJ/arcgis/rest/services/Leon_County_Property_Damage_Form_May_Storm_Event/FeatureServer
- Layer: `survey` (`esriGeometryPoint`)
- Owner: `cakee`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
