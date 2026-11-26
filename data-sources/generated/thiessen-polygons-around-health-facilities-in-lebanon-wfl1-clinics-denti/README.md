# Thiessen polygons around health facilities in Lebanon — Clinics, dentists, doctors, hospitals

WorldWideView Rust data-source package for `arcgis.4270c0f83813.l0`.

ArcGIS FeatureServer layer 'Clinics, dentists, doctors, hospitals' from 'Thiessen polygons around health facilities in Lebanon_WFL1'. Based on health facility points from the Humanitarian Data Exchange, I created a layer that includes clinics, doctors, dentists, and hospitals, and created Thiessen polygons around these

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4270c0f838134ae5afb0b7e098b43d73
- Service: https://services3.arcgis.com/tuNLpt6Wfhd22qmO/arcgis/rest/services/Thiessen_polygons_around_health_facilities_in_Lebanon_WFL1/FeatureServer
- Layer: `Clinics, dentists, doctors, hospitals` (`esriGeometryPoint`)
- Owner: `cs70_AUB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
