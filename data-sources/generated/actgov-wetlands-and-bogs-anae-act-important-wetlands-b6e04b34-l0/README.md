# ACTGOV Wetlands and Bogs ANAE — ACT Important Wetlands

WorldWideView Rust data-source package for `arcgis.b6e04b349080.l0`.

ArcGIS FeatureServer layer 'ACT Important Wetlands' from 'ACTGOV Wetlands and Bogs ANAE'. This dataset maps location of natural and modified wetlands, Ramsar wetlands, wetlands listed in the Directory of Important Wetlands (DIWA) and High Country bogs and fens in the ACT. The wetlands are classified using the ANAE Australian National Aquatic Ecosystem Framework.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b6e04b34908044e4bb56169e1129ca4f
- Service: https://services1.arcgis.com/E5n4f1VY84i0xSjy/arcgis/rest/services/ACTGOV_Wetlands_ANAE/FeatureServer
- Layer: `ACT Important Wetlands` (`esriGeometryPolygon`)
- Owner: `environment_ACTGOV`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
