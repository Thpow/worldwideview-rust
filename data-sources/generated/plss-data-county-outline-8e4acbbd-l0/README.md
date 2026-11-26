# PLSS Data — County Outline

WorldWideView Rust data-source package for `arcgis.8e4acbbd636a.l0`.

ArcGIS FeatureServer layer 'County Outline' from 'PLSS_Data'. Guernsey County Cadastral Data

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8e4acbbd636a4d3da4a82a17d45e23f4
- Service: https://services9.arcgis.com/AzRs53NrYn1BJHKY/arcgis/rest/services/PLSS_Data/FeatureServer
- Layer: `County Outline` (`esriGeometryPolygon`)
- Owner: `aswigart_GIS_Team`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
