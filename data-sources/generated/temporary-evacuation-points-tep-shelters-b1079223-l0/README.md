# Temporary Evacuation Points (TEP) — Shelters

WorldWideView Rust data-source package for `arcgis.b1079223c0bf.l0`.

ArcGIS FeatureServer layer 'Shelters' from 'Temporary Evacuation Points (TEP) '. A feature layer used to store pre-identified Temporary Evacuation Points (TEP) and maintain their status.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b1079223c0bf46afb1dd53454f542774
- Service: https://services9.arcgis.com/ztLwtMXzJMy86yJE/arcgis/rest/services/EmergencyShelters_ec68a60d133647ff9fe58e4541ed2427/FeatureServer
- Layer: `Shelters` (`esriGeometryPoint`)
- Owner: `eoc_em_sbcoem`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
