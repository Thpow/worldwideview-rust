# Washington, DC Forest Patches — Merged Features

WorldWideView Rust data-source package for `arcgis.f1baaead5b9c.l0`.

ArcGIS FeatureServer layer 'MergedFeatures' from 'Washington, DC Forest Patches'. Forest patches of Washington, DC created from a 2019 urban tree canopy map derived from 2019 orthoimagery and LiDAR data

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f1baaead5b9c444689d5c7a380af3947
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/Merge_DC_patches/FeatureServer
- Layer: `MergedFeatures` (`esriGeometryPolygon`)
- Owner: `USFSNorthResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
