# USFS Forest Admin Boundaries — Forest Administrative Boundaries

WorldWideView Rust data-source package for `arcgis.1667bde4fe76.l0`.

ArcGIS FeatureServer layer 'Forest Administrative Boundaries' from 'USFS Forest Admin Boundaries'. USFS Forest Administrative Boundaries including R05, R06, and the Humboldt Toyabe NF.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1667bde4fe76438aa649e1354a78a5d9
- Service: https://services5.arcgis.com/ZldHa25efPFpMmfB/arcgis/rest/services/USFS_Forest_Admin_Boundaries/FeatureServer
- Layer: `Forest Administrative Boundaries` (`esriGeometryPolygon`)
- Owner: `PCTA_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
