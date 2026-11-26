# Census2020 — Block2020 County

WorldWideView Rust data-source package for `arcgis.2aab57297afc.l1`.

ArcGIS FeatureServer layer 'Block2020_County' from 'Census2020'. Census2020, Geographies intersected with County 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2aab57297afc415cb5f49dabe3579c71
- Service: https://services1.arcgis.com/hVMNhMnY75fwfIFy/arcgis/rest/services/Census2020/FeatureServer
- Layer: `Block2020_County` (`esriGeometryPolygon`)
- Owner: `Srr2013`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
