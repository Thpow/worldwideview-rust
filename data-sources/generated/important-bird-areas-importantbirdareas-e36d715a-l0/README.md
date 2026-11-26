# Important Bird Areas

WorldWideView Rust data-source package for `arcgis.e36d715a89ff.l0`.

ArcGIS FeatureServer layer 'ImportantBirdAreas' from 'Important Bird Areas'. Important Bird Areas (IBAs) in Howe Sound/Átl’ka7tsem support threatened bird species, large flocks of birds and birds with a limited range or habitat. IBAs hold international significance for conserving birds and biodiversity.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e36d715a89ff44c999e52f74f8ebc6e6
- Service: https://services9.arcgis.com/rLkpFp1GxgPDr9HL/arcgis/rest/services/ImportantBirdAreas/FeatureServer
- Layer: `ImportantBirdAreas` (`esriGeometryPolygon`)
- Owner: `dsfgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
