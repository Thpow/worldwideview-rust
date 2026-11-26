# sstine GIS510 Project — Suitable Land Areas

WorldWideView Rust data-source package for `arcgis.e16e183ce61d.l1`.

ArcGIS FeatureServer layer 'Suitable Land Areas' from 'sstine_GIS510_Project_WFL1'. A map of the suitable land areas for solar panel farming based on the criteria of 1) barren and cultivated land cover and 2) rocky or dry soil taxonomy in eastern NC. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e16e183ce61d491ca2d1230346a62521
- Service: https://services1.arcgis.com/aT1T0pU1ZdpuDk1t/arcgis/rest/services/sstine_GIS510_Project_WFL1/FeatureServer
- Layer: `Suitable Land Areas` (`esriGeometryPolygon`)
- Owner: `sfearon_NCSU`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
