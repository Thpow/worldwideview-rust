# Monthly COVID ENV Conditions With Cases

WorldWideView Rust data-source package for `arcgis.ff7b98c4ab8d.l0`.

ArcGIS FeatureServer layer 'Monthly_COVID_ENV_Conditions_With_Cases' from 'Monthly_COVID_ENV_Conditions_With_Cases'. COVID-19 confirmed daily cases aggregated to months matched with US counties nd territories before vaccine was administered. Variables are: MEAN_d2m = Average Monthly Dew Point Temperature, MEAN_stl1 = Average Monthly Soil Temperature, MEAN_swvl1 = Average Monthly Soil Moisture, MEAN_t2m = Average Monthly Temperature, SUM_tp = Sum of Monthly Precip

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ff7b98c4ab8d4595a6ab8a270a07c883
- Service: https://services.arcgis.com/UnTXoPXBYERF0OH6/arcgis/rest/services/Monthly_COVID_ENV_Conditions_With_Cases/FeatureServer
- Layer: `Monthly_COVID_ENV_Conditions_With_Cases` (`esriGeometryPolygon`)
- Owner: `_pjf927`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
