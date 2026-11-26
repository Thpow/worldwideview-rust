# NorCal Burns 1900 to 2023 — NorCal Burns Late1880s 2023

WorldWideView Rust data-source package for `arcgis.6a0cf6197395.l0`.

ArcGIS FeatureServer layer 'NorCal_Burns_Late1880s_2023' from 'NorCal Burns 1900 to 2023'. Provides a reasonable view of the spatial distribution of past large fires. Due to missing perimeters (see Use Limitations) this layer should be used carefully for statistical analysis and reporting. Please contact the CAL FIRE Fire and Resource Assessment Program for a detailed explanation of the limitations of the data. Joined with ESRI's Current

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6a0cf61973954bcf8da4834a4d78ef3d
- Service: https://services5.arcgis.com/nzDDYLS2T557vu92/arcgis/rest/services/NorCal_Burns_1900_to_Current/FeatureServer
- Layer: `NorCal_Burns_Late1880s_2023` (`esriGeometryPolygon`)
- Owner: `YurokTribe`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
