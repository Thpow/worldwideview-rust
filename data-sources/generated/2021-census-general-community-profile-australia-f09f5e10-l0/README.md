# 2021 Census - General Community Profile — Australia

WorldWideView Rust data-source package for `arcgis.f09f5e102b36.l0`.

ArcGIS FeatureServer layer 'Australia' from '2021 Census - General Community Profile'. This layer provides a selection of the General Community Profile information from the ABS 2021 census. Data is available for Country, States, Greater Capital City Statistical Area, Local Government Area, Statistical Area Level 1 & 2, and Suburb and Localities boundaries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f09f5e102b3640a49721d1ec1a6e7699
- Service: https://services1.arcgis.com/vHnIGBHHqDR6y0CR/arcgis/rest/services/2021_ABS_General_Community_Profile/FeatureServer
- Layer: `Australia` (`esriGeometryPolygon`)
- Owner: `Esri_Australia`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
