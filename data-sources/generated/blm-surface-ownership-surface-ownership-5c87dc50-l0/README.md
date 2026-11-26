# BLM Surface Ownership: Surface Ownership

WorldWideView Rust data-source package for `arcgis.5c87dc501a4b.l0`.

ArcGIS FeatureServer layer 'Surface Ownership' from 'BLM Surface Ownership'. To provide a current delineation of the surface ownership and/or surface management in the state of New Mexico.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5c87dc501a4b4906a254e7740748b037
- Service: https://services.arcgis.com/hOpd7wfnKm16p9D9/arcgis/rest/services/BLM_Surface_Ownership/FeatureServer
- Layer: `Surface Ownership` (`esriGeometryPolygon`)
- Owner: `nmdot`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
