# Vegas Loop

WorldWideView Rust data-source package for `arcgis.8c23af2a1705.l0`.

ArcGIS FeatureServer layer 'LOOP' from 'Vegas Loop'. Line feature portraying the Boring Company's Vegas loop tunnel system

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8c23af2a170546d9a2471fe6c5888e68
- Service: https://services1.arcgis.com/F1v0ufATbBQScMtY/arcgis/rest/services/Vegas_Loop/FeatureServer
- Layer: `LOOP` (`esriGeometryPolyline`)
- Owner: `rdanser_lasvegas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
