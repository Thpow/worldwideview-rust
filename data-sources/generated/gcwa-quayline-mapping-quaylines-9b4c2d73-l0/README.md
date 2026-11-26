# GCWA Quayline Mapping — Quaylines

WorldWideView Rust data-source package for `arcgis.9b4c2d73a6a8.l0`.

ArcGIS FeatureServer layer 'QUAYLINES' from 'GCWA Quayline Mapping '. 2023 Quayline mapping for the GC waterways in line with the Tidal Works Policy 2023.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9b4c2d73a6a8460f9791778ce090f749
- Service: https://services5.arcgis.com/VI5qA8qeTBPjMWen/arcgis/rest/services/GCWA_Quayline_Mapping_/FeatureServer
- Layer: `QUAYLINES` (`esriGeometryPolyline`)
- Owner: `joel.bienefelt`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
