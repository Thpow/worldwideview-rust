# LOSCO GRP

WorldWideView Rust data-source package for `arcgis.e51036821e2d.l0`.

ArcGIS FeatureServer layer 'LOSCO_GRP' from 'LOSCO_GRP'. This Geographic Response Plan (GRP) is an annex to 1) the New Orleans Area Contingency Plan (NOACP) for Captain of the Port (COTP) New Orleans, 2) Morgan City Area Contingency Plan for COTP Morgan City, and 3) Port Arthur Area Contingency Plan for COTP Port Arthur - MSU Lake Charles. The data are a key element of both facility and vessel contingenc

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e51036821e2d46d0b4c27da13de7c711
- Service: https://services1.arcgis.com/iTDJzT8BuoWYVLqX/arcgis/rest/services/LOSCO_GRP/FeatureServer
- Layer: `LOSCO_GRP` (`esriGeometryPoint`)
- Owner: `sstrayve_WittObriens`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
