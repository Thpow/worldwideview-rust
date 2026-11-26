# LRL OPS Public Water Info — LRL Public Water Info Daily Lake Report

WorldWideView Rust data-source package for `arcgis.e77fa9b3e036.l0`.

ArcGIS FeatureServer layer 'LRL_PublicWaterInfo_DailyLakeReport' from 'LRL_OPS_PublicWaterInfo'. USACE LRL (Louisville) District data showing water management data. Feature layers containing data from various sources. This data includes: daily lake report (today's pool, summer pool, flood pool), water managment data (inflow, outflow), release forecast, water quality info (water temperature, and dissolved oxygen etc). Projects in this feature l

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e77fa9b3e0364d1ba12636def3ebc1b2
- Service: https://services2.arcgis.com/Gxjpth7iW1Xoiixo/arcgis/rest/services/LRL_OPS_PublicWaterInfo/FeatureServer
- Layer: `LRL_PublicWaterInfo_DailyLakeReport` (`esriGeometryPoint`)
- Owner: `AGOL_BSM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
