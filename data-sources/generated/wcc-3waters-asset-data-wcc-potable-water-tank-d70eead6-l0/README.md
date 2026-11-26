# WCC 3Waters Asset Data — WCC Potable Water Tank

WorldWideView Rust data-source package for `arcgis.d70eead642bf.l0`.

ArcGIS FeatureServer layer 'WCC Potable Water Tank' from 'WCC 3Waters Asset Data'. WCC 3 Waters Asset Data exported out of Master Database at Wellington Water Ltd (WWL). Made up of 19 layers. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d70eead642bf49e393a3b199f0c63e8c
- Service: https://services7.arcgis.com/2ECs938g489DMWjt/arcgis/rest/services/WCC_3Waters_Asset_Data/FeatureServer
- Layer: `WCC Potable Water Tank` (`esriGeometryPoint`)
- Owner: `wwl_administrator`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
