# Sewer — Network Structures

WorldWideView Rust data-source package for `arcgis.1c5ae6ada12d.l0`.

ArcGIS FeatureServer layer 'Network Structures' from 'Sewer'. Map layers that represent the sanitary sewer network with cartography designed for publishing.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1c5ae6ada12d423f9c8b6cbf0dccad84
- Service: https://services2.arcgis.com/rgOD8zuCAvNTpZCK/arcgis/rest/services/Sewer/FeatureServer
- Layer: `Network Structures` (`esriGeometryPoint`)
- Owner: `MapTroyNY`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
