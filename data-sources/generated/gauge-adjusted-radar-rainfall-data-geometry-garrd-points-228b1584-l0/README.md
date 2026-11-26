# Gauge Adjusted Radar Rainfall Data Geometry — garrd points

WorldWideView Rust data-source package for `arcgis.228b1584b89a.l0`.

ArcGIS FeatureServer layer 'garrd_points' from 'Gauge Adjusted Radar Rainfall Data Geometry'. Geometry for 3RWW's Gauge-Adjusted Radar Rainfall Data. Note: this layer doesn't contain any rainfall data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=228b1584b89a45308ed4256c5bedd43d
- Service: https://services6.arcgis.com/dMKWX9NPCcfmaZl3/arcgis/rest/services/garrd/FeatureServer
- Layer: `garrd_points` (`esriGeometryPoint`)
- Owner: `CM_3RWW`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
