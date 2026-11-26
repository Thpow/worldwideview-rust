# Orono Features — Trails

WorldWideView Rust data-source package for `arcgis.070d2301594d.l0`.

ArcGIS FeatureServer layer 'Trails' from 'OronoFeatures'. Features for Public Viewer

- ArcGIS item: https://www.arcgis.com/home/item.html?id=070d2301594d427486a112dd7ae19b6c
- Service: https://services.arcgis.com/42HL8w3LvBbvPLB3/arcgis/rest/services/OronoFeatures/FeatureServer
- Layer: `Trails` (`esriGeometryPolyline`)
- Owner: `admin_Orono`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
