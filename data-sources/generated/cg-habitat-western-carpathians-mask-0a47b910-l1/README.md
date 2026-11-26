# CG habitat — Western Carpathians mask

WorldWideView Rust data-source package for `arcgis.0a47b910af93.l1`.

ArcGIS FeatureServer layer 'Western_Carpathians_mask' from 'CG_habitat'. Patches of suitable habitat

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0a47b910af9347769429c80f0ed859d8
- Service: https://services8.arcgis.com/0hQCisFJf25NtYVr/arcgis/rest/services/CG_habitat/FeatureServer
- Layer: `Western_Carpathians_mask` (`esriGeometryPolygon`)
- Owner: `SPECLab`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
