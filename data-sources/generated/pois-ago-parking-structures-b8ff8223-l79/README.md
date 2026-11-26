# Pois (AGO) — Parking Structures

WorldWideView Rust data-source package for `arcgis.b8ff822338a2.l79`.

ArcGIS FeatureServer layer 'Parking Structures' from 'POIs (AGO)'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b8ff822338a24f4b8f882707e4c93a00
- Service: https://services9.arcgis.com/mXNwDpiENQiMIzRv/arcgis/rest/services/POIs/FeatureServer
- Layer: `Parking Structures` (`esriGeometryPoint`)
- Owner: `AdminAGO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
