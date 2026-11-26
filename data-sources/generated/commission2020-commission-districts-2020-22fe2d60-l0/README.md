# Commission2020 — Commission Districts 2020

WorldWideView Rust data-source package for `arcgis.22fe2d604674.l0`.

ArcGIS FeatureServer layer 'Commission Districts 2020' from 'Commission2020'. Rutherford County Commission Districts as approved by the Rutherford County Commission on 14 OCT 21 per the 2020 Census. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=22fe2d60467447cb9bf3bfdefbeba637
- Service: https://services.arcgis.com/36I6IHIdr660pAyH/arcgis/rest/services/Commission2020/FeatureServer
- Layer: `Commission Districts 2020` (`esriGeometryPolygon`)
- Owner: `nashvillen`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
