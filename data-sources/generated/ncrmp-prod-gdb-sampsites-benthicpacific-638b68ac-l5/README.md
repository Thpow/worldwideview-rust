# NCRMP Prod — SampSites Benthic Pacific

WorldWideView Rust data-source package for `arcgis.638b68acf9a1.l5`.

ArcGIS FeatureServer layer 'SampSites_BenthicPacific' from 'NCRMP_Prod_gdb'. This file geodatabase supports the NCRMP Data Visualization Tool https://noaa.maps.arcgis.com/home/item.html?id=fdd16e56c8964bee82679e0b86ea87d8 It is not intended to be accessed outside of that framework.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=638b68acf9a147e7966d89146d320be7
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/NCRMP_Prod_gdb/FeatureServer
- Layer: `SampSites_BenthicPacific` (`esriGeometryPoint`)
- Owner: `NCRMP.VizTool_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
