# Selected structures for RPL public facing map — Structures Test

WorldWideView Rust data-source package for `arcgis.00e3a60dbfe5.l0`.

ArcGIS FeatureServer layer 'Structures_Test' from 'Selected structures for RPL public facing map'. Data extracted from the core Sustrans dataset showing selected structures (bridges, tunnels, viaducts) along the NCN, maintained by Sustrans and/or RPL

- ArcGIS item: https://www.arcgis.com/home/item.html?id=00e3a60dbfe54f71a3fc702f5a50ac52
- Service: https://services5.arcgis.com/1ZHcUS1lwPTg4ms0/arcgis/rest/services/Selected_structures_for_RPL_public_facing_map/FeatureServer
- Layer: `Structures_Test` (`esriGeometryPoint`)
- Owner: `kimberley.brathwaite_Sustrans_UK`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
