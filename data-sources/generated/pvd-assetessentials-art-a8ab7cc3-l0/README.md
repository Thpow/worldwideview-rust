# PVD Asset Essentials — Art

WorldWideView Rust data-source package for `arcgis.a8ab7cc3bf4b.l0`.

ArcGIS FeatureServer layer 'Art' from 'PVD_AssetEssentials'. gis data for Providence Parks and Asset Essentials

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a8ab7cc3bf4b49e39b85100daffd29d2
- Service: https://services6.arcgis.com/wv9mHoqblhTsnqdG/arcgis/rest/services/PVD_AssetEssentials/FeatureServer
- Layer: `Art` (`esriGeometryPoint`)
- Owner: `PVDGIS_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
