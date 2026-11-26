# Bar Harbor Wetlands 2025

WorldWideView Rust data-source package for `arcgis.a1611e1bb025.l0`.

ArcGIS FeatureServer layer 'BarHarborWetlands_2025' from 'BarHarborWetlands_2025'. This dataset is created by aerial imagery from the USFWS National Wetlands Inventory (NWI). It is clipped to the extent of Bar Harbor and was created by USFWS in May 2025. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a1611e1bb025459c8af5f3982ccbf80f
- Service: https://services6.arcgis.com/7Lm93x9Uy4DQZA99/arcgis/rest/services/BarHarborWetlands_2025/FeatureServer
- Layer: `BarHarborWetlands_2025` (`esriGeometryPolygon`)
- Owner: `cpajka_barharbor`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
