# Irrigation

WorldWideView Rust data-source package for `arcgis.0c7016195ab5.l0`.

ArcGIS FeatureServer layer 'Irrigation' from 'Irrigation'. 24k Streams from DNR data adapted for Clallam County use. This is Clallam County's main stream layer for analysis use.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0c7016195ab547f68b5d4a3507de9f76
- Service: https://services8.arcgis.com/noCZ2SM2C0rVag8y/arcgis/rest/services/Irrigation/FeatureServer
- Layer: `Irrigation` (`esriGeometryPolyline`)
- Owner: `webdownloads`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
