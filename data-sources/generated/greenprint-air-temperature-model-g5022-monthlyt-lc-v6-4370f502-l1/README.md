# Greenprint Air Temperature Model — G5022 MonthlyT LC

WorldWideView Rust data-source package for `arcgis.4370f502a9f7.l1`.

ArcGIS FeatureServer layer 'G5022_MonthlyT_LC_V6' from 'Greenprint Air Temperature Model'. This layer contains the modeled air temperature for Louisville, KY. 100x100 meter grid cells are used to summarize the air temperature. The model utilizes NAIP satellite imagery to classify land cover type in 2016 and 2022. Summer weather from 2024 is then used to model expected temperatures based on the land cover. This data was developed by Dr. B

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4370f502a9f74b16b013c8e369858b09
- Service: https://services1.arcgis.com/cRvLdSPAsRupRo7I/arcgis/rest/services/Greenprint_Heat_Model_WFL1/FeatureServer
- Layer: `G5022_MonthlyT_LC_V6` (`esriGeometryPolygon`)
- Owner: `sgwill08`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
