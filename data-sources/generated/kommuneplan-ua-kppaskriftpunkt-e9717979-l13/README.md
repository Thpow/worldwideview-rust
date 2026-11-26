# Kommuneplan UA — Kp Paskrift Punkt (origo admin.kongsberg)

WorldWideView Rust data-source package for `arcgis.e9717979cb67.l13`.

ArcGIS FeatureServer layer 'KpPaskriftPunkt' from 'Kommuneplan_UA'. Feature service med plandata

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e9717979cb6745ce9ac31086239b6cb3
- Service: https://services-eu1.arcgis.com/GTQv7BSJVIHXMx2p/arcgis/rest/services/Kommuneplan_UA/FeatureServer
- Layer: `KpPaskriftPunkt` (`esriGeometryPoint`)
- Owner: `origo_admin.kongsberg`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
