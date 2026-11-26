# Gulf AIS Monthly Vessel Traffic 2022 — Gulf US Vessel Traffic 2022 12 clean

WorldWideView Rust data-source package for `arcgis.b8c2fe61b5c5.l0`.

ArcGIS FeatureServer layer 'Gulf_US_Vessel_Traffic_2022_12_clean' from 'Gulf AIS Monthly Vessel Traffic 2022'. Generalized AIS tracks of US vessel traffic in 2022. AIS tracks have been clipped to the CETACEAN study boundary.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b8c2fe61b5c54c28b3ab72e136725df1
- Service: https://services6.arcgis.com/2DGR1sZBUvcPcd8Z/arcgis/rest/services/2022Clean_Gulf_gdb/FeatureServer
- Layer: `Gulf_US_Vessel_Traffic_2022_12_clean` (`esriGeometryPolyline`)
- Owner: `GCOOS_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
