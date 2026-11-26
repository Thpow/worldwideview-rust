# SCPAC trailmap collection — Information points

WorldWideView Rust data-source package for `arcgis.13346eba1b8d.l1`.

ArcGIS FeatureServer layer 'Information_points' from 'SCPAC_trailmap_collection_WFL1'. This map is the collection of features to be featured in the new SCPAC trail map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=13346eba1b8d4ad197467035db4602da
- Service: https://services1.arcgis.com/lDFzr3JyGEn5Eymu/arcgis/rest/services/SCPAC_trailmap_collection_WFL1/FeatureServer
- Layer: `Information_points` (`esriGeometryPoint`)
- Owner: `GIS_Help_audubon`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
