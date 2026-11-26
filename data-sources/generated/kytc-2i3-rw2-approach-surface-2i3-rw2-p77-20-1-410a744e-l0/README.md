# KYTC - 2I3 RW2 Approach Surface

WorldWideView Rust data-source package for `arcgis.410a744e33a5.l0`.

ArcGIS FeatureServer layer '2I3_RW2_P77_20_1' from 'KYTC - 2I3 RW2 Approach Surface'. This layer displays the A(V) approach surface for Runway 2 at Rough River State Park Airport (2I3) in Kentucky, which protects aircraft making visual landings at smaller utility runways.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=410a744e33a54908a90bd3afcac9fcca
- Service: https://services2.arcgis.com/CcI36Pduqd0OR4W9/arcgis/rest/services/2I3_RW2_P77_20_1_/FeatureServer
- Layer: `2I3_RW2_P77_20_1` (`esriGeometryPolygon`)
- Owner: `KYTCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
