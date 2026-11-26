# TMDL — TMDL Streams

WorldWideView Rust data-source package for `arcgis.8b3e2b4a8c19.l0`.

ArcGIS FeatureServer layer 'TMDL Streams' from 'TMDL'. DO NOT USE! This dataset is for general reference purposes only. It presents current-state snapshots of designated uses assigned to Arizona streams. It is not and should not be considered the final or authoritative legal documentation for designated uses assigned to Arizona streams.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8b3e2b4a8c194a47a614a0328790d593
- Service: https://services.arcgis.com/SzoH1oFM2apCSkx3/arcgis/rest/services/TMDL/FeatureServer
- Layer: `TMDL Streams` (`esriGeometryPolyline`)
- Owner: `adeq_gisnp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
