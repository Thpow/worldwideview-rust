# CAG update

WorldWideView Rust data-source package for `arcgis.e2ac96a369e0.l0`.

ArcGIS FeatureServer layer 'CAG_update' from 'CAG_update'. This layer contains information about locations with coastal access for the general public in the state of Connecticut, including state-owned, town-owned, and privately-owned sites. Recommended zoom scales 1:5,000 - 1:500,000.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e2ac96a369e043058700f68e55c39b1c
- Service: https://services1.arcgis.com/FjPcSmEFuDYlIdKC/arcgis/rest/services/CAG_update/FeatureServer
- Layer: `CAG_update` (`esriGeometryPoint`)
- Owner: `Jacque.Benway_CTDEEP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
