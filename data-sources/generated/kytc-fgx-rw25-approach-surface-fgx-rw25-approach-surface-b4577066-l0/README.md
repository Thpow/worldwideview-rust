# KYTC - FGX RW25 Approach Surface

WorldWideView Rust data-source package for `arcgis.b45770666337.l0`.

ArcGIS FeatureServer layer 'FGX RW25 Approach Surface' from 'KYTC - FGX RW25 Approach Surface'. This layer displays the A(V) approach surface for Runway 25 at FGX in Kentucky, which protects aircraft making visual landings at smaller utility runways.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b4577066633741098e38604604dd74f8
- Service: https://services2.arcgis.com/CcI36Pduqd0OR4W9/arcgis/rest/services/FGX_RW25_Approach_Surface/FeatureServer
- Layer: `FGX RW25 Approach Surface` (`esriGeometryPolygon`)
- Owner: `KYTCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
