# Buckeye Trail in LMP Public — Buckeye Trail in Lake Metroparks

WorldWideView Rust data-source package for `arcgis.95bfbdfa50df.l0`.

ArcGIS FeatureServer layer 'Buckeye Trail in Lake Metroparks' from 'BuckeyeTrail in LMP Public'. The Buckeye Trail is a 1,444-mile long trail that loops the entire state of Ohio. This layer only shows those parts of the trail that are within Lake Metroparks boundaries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=95bfbdfa50df43d28654713f0945b741
- Service: https://services5.arcgis.com/rSEU73LH8rcqHJ12/arcgis/rest/services/BuckeyeTrail_in_LMP_2024/FeatureServer
- Layer: `Buckeye Trail in Lake Metroparks` (`esriGeometryPolyline`)
- Owner: `lmpgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
