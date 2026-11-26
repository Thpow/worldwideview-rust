# Monthly US Vessel Traffic 2021 — US Vessel Traffic 2021 01 gen

WorldWideView Rust data-source package for `arcgis.e57e12c90eef.l0`.

ArcGIS FeatureServer layer 'US_Vessel_Traffic_2021_01_gen' from 'Monthly US Vessel Traffic 2021'. Generalized AIS tracks of US vessel traffic in 2021. AIS tracks have been clippd to the CETACEAN study boundary. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e57e12c90eef424c9a01345b006a22bf
- Service: https://services1.arcgis.com/qr14biwnHA6Vis6l/arcgis/rest/services/Monthly_US_Vessel_Traffic_2021/FeatureServer
- Layer: `US_Vessel_Traffic_2021_01_gen` (`esriGeometryPolyline`)
- Owner: `pallavi.tummeti@tamu.edu_tamu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
