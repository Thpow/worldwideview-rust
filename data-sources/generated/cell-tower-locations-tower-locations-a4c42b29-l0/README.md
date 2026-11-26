# Cell Tower Locations

WorldWideView Rust data-source package for `arcgis.a4c42b29b2af.l0`.

ArcGIS FeatureServer layer 'Tower_Locations' from 'Cell Tower Locations'. Cell Tower locations with lidar derived heights

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a4c42b29b2af4104bda877926f516263
- Service: https://services9.arcgis.com/XRrSFvEwSsReIxuA/arcgis/rest/services/Cell_Tower_Locations/FeatureServer
- Layer: `Tower_Locations` (`esriGeometryPoint`)
- Owner: `GISMillcreek`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
