# Incident Command — Incident Resources

WorldWideView Rust data-source package for `arcgis.f2434667fea0.l0`.

ArcGIS FeatureServer layer 'Incident Resources' from 'Incident Command'. Feature service showing natural and human related hazards during an emergency

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f2434667fea04214b625b946b1531338
- Service: https://services.arcgis.com/m4mbGGEvcQUVsnNy/arcgis/rest/services/Incident_Command/FeatureServer
- Layer: `Incident Resources` (`esriGeometryPoint`)
- Owner: `Aoday_shoreline`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
