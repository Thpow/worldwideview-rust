# Drought 2023

WorldWideView Rust data-source package for `arcgis.1d3295ec735b.l0`.

ArcGIS FeatureServer layer 'Drought2023' from 'Drought 2023_WFL1'. Drought Map according to A.U.S Drought Monitor which release data every Thursday.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1d3295ec735b4585afa7f1bee0a85f6a
- Service: https://services1.arcgis.com/BkEmXKuPzvnbC7ZB/arcgis/rest/services/Drought_2023_WFL1/FeatureServer
- Layer: `Drought2023` (`esriGeometryPolygon`)
- Owner: `allawi_scgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
