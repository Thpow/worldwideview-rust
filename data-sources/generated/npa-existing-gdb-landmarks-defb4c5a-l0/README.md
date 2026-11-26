# NPA Existing — Landmarks

WorldWideView Rust data-source package for `arcgis.defb4c5a8378.l0`.

ArcGIS FeatureServer layer 'Landmarks' from 'NPA_Existing_gdb'. Feature layers of existing features and infrastructure within the immediate environment of NPA

- ArcGIS item: https://www.arcgis.com/home/item.html?id=defb4c5a837848a99fb7256b5229912f
- Service: https://services3.arcgis.com/3bMuoPxIlrlggeYg/arcgis/rest/services/NPA_Existing_gdb/FeatureServer
- Layer: `Landmarks` (`esriGeometryPoint`)
- Owner: `pristinemarkng`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
