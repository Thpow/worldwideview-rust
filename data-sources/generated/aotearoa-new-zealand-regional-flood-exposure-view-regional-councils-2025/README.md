# Aotearoa New Zealand Regional Flood Exposure View — regional councils 2025

WorldWideView Rust data-source package for `arcgis.4b24b5f13e16.l1`.

ArcGIS FeatureServer layer 'regional_councils_2025' from 'Aotearoa New Zealand Regional Flood Exposure View'. This layer displays regional flood exposure data across Aotearoa New Zealand, highlighting areas where people, buildings, and infrastructure are exposed to floodwaters from a 1% annual exceedance probability (AEP) rainfall event. It includes scenarios for the current climate and projected conditions under 1°C, 2°C, and 3°C of additional warming.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4b24b5f13e1641b8a6ee1268d04447cd
- Service: https://services3.arcgis.com/fp1tibNcN9mbExhG/arcgis/rest/services/Aotearoa_New_Zealand_Regional_Flood_Exposure_View/FeatureServer
- Layer: `regional_councils_2025` (`esriGeometryPolygon`)
- Owner: `sturmanjd_NIWA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
