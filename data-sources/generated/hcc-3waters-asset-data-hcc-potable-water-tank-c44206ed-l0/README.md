# HCC 3Waters Asset Data — HCC Potable Water Tank

WorldWideView Rust data-source package for `arcgis.c44206edd5ab.l0`.

ArcGIS FeatureServer layer 'HCC Potable Water Tank' from 'HCC 3Waters Asset Data'. HCC 3Waters Asset Data exported from Master database at Wellington Water Ltd (WWL) . Made up of 19 layers for water, stormwater & wastewater networks. Please check the Data Update date when downloading from Open Data Portal. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c44206edd5ab4637b2c214a6de15e678
- Service: https://services7.arcgis.com/2ECs938g489DMWjt/arcgis/rest/services/HCC_3Waters_Asset_Data/FeatureServer
- Layer: `HCC Potable Water Tank` (`esriGeometryPoint`)
- Owner: `wwl_administrator`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
