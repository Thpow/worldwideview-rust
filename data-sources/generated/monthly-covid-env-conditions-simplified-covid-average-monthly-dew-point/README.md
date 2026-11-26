# Monthly COVID ENV Conditions Simplified — COVID Average Monthly Dew Point Temp

WorldWideView Rust data-source package for `arcgis.400f863ab5d1.l1`.

ArcGIS FeatureServer layer 'COVID_Average_Monthly_Dew_Point_Temp' from 'Monthly COVID ENV Conditions Simplified'. COVID-19 confirmed daily cases aggregated to months matched with SIMPLIFIED US counties and territories before vaccine was administered. Variables are: MEAN_d2m = Average Monthly Dew Point Temperature, MEAN_stl1 = Average Monthly Soil Temperature, MEAN_swvl1 = Average Monthly Soil Moisture, MEAN_t2m = Average Monthly Temperature, SUM_tp = Sum of Mo

- ArcGIS item: https://www.arcgis.com/home/item.html?id=400f863ab5d144f69ed74562e1434500
- Service: https://services.arcgis.com/UnTXoPXBYERF0OH6/arcgis/rest/services/Monthly_COVID_ENV_Conditions_Simplified/FeatureServer
- Layer: `COVID_Average_Monthly_Dew_Point_Temp` (`esriGeometryPolygon`)
- Owner: `_pjf927`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
