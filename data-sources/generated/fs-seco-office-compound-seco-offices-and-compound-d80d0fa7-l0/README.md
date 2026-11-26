# FS SECO Office Compound — SECO Offices and Compound

WorldWideView Rust data-source package for `arcgis.d80d0fa75f26.l0`.

ArcGIS FeatureServer layer 'SECO Offices and Compound' from 'FS_SECO_Office_Compound'. Hosted feature layer containing lot boundaries of current SECO Energy's compunds for corporate office location and member service center locations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d80d0fa75f2647ebb21a45758251b208
- Service: https://services3.arcgis.com/d06OFHvJIJqOZ5tk/arcgis/rest/services/FS_SECO_Office_Compound/FeatureServer
- Layer: `SECO Offices and Compound` (`esriGeometryPolygon`)
- Owner: `ramon.deleon_seco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
