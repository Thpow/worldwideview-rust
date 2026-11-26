# Gulf AIS Monthly Vessel Traffic 2021 — Gulf US Vessel Traffic 2021 12 clean

WorldWideView Rust data-source package for `arcgis.1b36a91d7903.l0`.

ArcGIS FeatureServer layer 'Gulf_US_Vessel_Traffic_2021_12_clean' from 'Gulf AIS Monthly Vessel Traffic  2021'. Generalized AIS tracks of US vessel traffic in 2021. AIS tracks have been clipped to the CETACEAN study boundary.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1b36a91d79034c5e889c26531c3ce6af
- Service: https://services6.arcgis.com/2DGR1sZBUvcPcd8Z/arcgis/rest/services/2021Clean_Gulf_gdb/FeatureServer
- Layer: `Gulf_US_Vessel_Traffic_2021_12_clean` (`esriGeometryPolyline`)
- Owner: `GCOOS_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
