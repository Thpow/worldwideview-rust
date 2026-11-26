# Street: Street

WorldWideView Rust data-source package for `arcgis.aac0a6700a8f.l0`.

ArcGIS FeatureServer layer 'Street' from 'Street'. The Street layer contains all streets, roads, drives and highways for Sarasota County. The layer is segmented by subtype, speed limit, address range, and maintenance entity.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aac0a6700a8f42398682e691de2f5348
- Service: https://ags3.scgov.net/server/rest/services/Hosted/Street/FeatureServer
- Layer: `Street` (`esriGeometryPolyline`)
- Owner: `dcoley_sarco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
