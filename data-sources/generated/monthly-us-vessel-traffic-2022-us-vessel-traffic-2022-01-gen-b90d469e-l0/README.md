# Monthly US Vessel Traffic 2022 — US Vessel Traffic 2022 01 gen

WorldWideView Rust data-source package for `arcgis.b90d469e32b2.l0`.

ArcGIS FeatureServer layer 'US_Vessel_Traffic_2022_01_gen' from 'Monthly US Vessel Traffic 2022'. Generalized AIS tracks of US vessel traffic in 2022. AIS tracks have been clippd to the CETACEAN study boundary. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b90d469e32b2412f85b2f40364766399
- Service: https://services1.arcgis.com/qr14biwnHA6Vis6l/arcgis/rest/services/US_Vessel_Traffic_2022_gdb/FeatureServer
- Layer: `US_Vessel_Traffic_2022_01_gen` (`esriGeometryPolyline`)
- Owner: `pallavi.tummeti@tamu.edu_tamu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
