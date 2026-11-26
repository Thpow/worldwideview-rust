# KBAsGlobal

WorldWideView Rust data-source package for `arcgis.f6ba2ac9b45f.l0`.

ArcGIS FeatureServer layer 'KBAsGlobal' from 'KBAsGlobal'. Global Dataset containing the current boundaries (16,234) for Key Biodiversity Areas (KBAs). This file contains the June 2024 edition of the The World Database of Key Biodiversity Areas (WDKBA) Spatial Dataset.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f6ba2ac9b45f48ffa5db63133fb905ef
- Service: https://services1.arcgis.com/lDFzr3JyGEn5Eymu/arcgis/rest/services/KBAsGlobal/FeatureServer
- Layer: `KBAsGlobal` (`esriGeometryPolygon`)
- Owner: `ngarnica_audubon`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
