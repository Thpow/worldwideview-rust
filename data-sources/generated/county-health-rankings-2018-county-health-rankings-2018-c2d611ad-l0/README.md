# County Health Rankings 2018: County Health Rankings 2018

WorldWideView Rust data-source package for `arcgis.c2d611adace9.l0`.

ArcGIS FeatureServer layer 'County Health Rankings 2018' from 'County Health Rankings 2018'. This layer displays data from the County Health Rankings 2018 report. Includes measures of health factors (e.g., uninsured, child poverty, physical inactivity) & health outcomes (e.g., life expectancy, low birth weight) for counties in the United States. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c2d611adace94b488bfbf280dd591a7c
- Service: https://services1.arcgis.com/4yjifSiIG17X0gW4/arcgis/rest/services/CountyHealthRankings_2018/FeatureServer
- Layer: `County Health Rankings 2018` (`esriGeometryPolygon`)
- Owner: `esri_policy_maps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
