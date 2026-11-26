# KYTC - 2I3 RW20 Approach Surface

WorldWideView Rust data-source package for `arcgis.213d1a9cfcf7.l0`.

ArcGIS FeatureServer layer '2I3_RW20_P77_20_1' from 'KYTC - 2I3 RW20 Approach Surface'. This layer displays the A(V) approach surface for Runway 20 at 2I3 in Kentucky, which protects aircraft making visual landings at smaller utility runways.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=213d1a9cfcf74a829b353fdb77eda4aa
- Service: https://services2.arcgis.com/CcI36Pduqd0OR4W9/arcgis/rest/services/2I3_RW20_P77_20_1/FeatureServer
- Layer: `2I3_RW20_P77_20_1` (`esriGeometryPolygon`)
- Owner: `KYTCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
