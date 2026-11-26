# WIC Needs Assessment 2021

WorldWideView Rust data-source package for `arcgis.dae61226f3cc.l0`.

ArcGIS FeatureServer layer 'WIC Needs Assessment 2021' from 'WIC Needs Assessment 2021'. WIC Program Needs Assessment developed by Massachusetts Department of Public Health (MDPH) Advisory Committee, as of October 1/2021. Neighborhoods are based on zip code boundaries with adjustments by the MDPH.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dae61226f3cc4426bdd5ebb5000afb3c
- Service: https://services.arcgis.com/sFnw0xNflSi8J0uh/arcgis/rest/services/WIC_Needs_Assessment_2021/FeatureServer
- Layer: `WIC Needs Assessment 2021` (`esriGeometryPolygon`)
- Owner: `153797_boston`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
