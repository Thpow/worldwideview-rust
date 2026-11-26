# Farmland (2020) — CDL 2020 Selected Crops

WorldWideView Rust data-source package for `arcgis.b659a6e83abd.l0`.

ArcGIS FeatureServer layer 'CDL_2020_SelectedCrops' from 'Farmland (2020)'. Crop-specific land cover data derived from the 2020 Cropland Data Layer (United States Department of Agriculture - Agricultural Statistics Service).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b659a6e83abd4566b114e81f983ab3c7
- Service: https://services3.arcgis.com/0OPQIK59PJJqLK0A/arcgis/rest/services/CDL_2020_SelectedCrops/FeatureServer
- Layer: `CDL_2020_SelectedCrops` (`esriGeometryPolygon`)
- Owner: `KylCenter`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
