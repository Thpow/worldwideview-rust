# Air pollution and cancer

WorldWideView Rust data-source package for `arcgis.aa4826ab571f.l0`.

ArcGIS FeatureServer layer 'NO2 concentration (μm/m³) (monthly average 07/2019)' from 'Air pollution and cancer'. NO2 concentration at Urban Observatory air monitoring stations (monthly average for July 2019) and the incidence of cancers (2013-2017).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aa4826ab571f48b3803c740a875d2e78
- Service: https://services3.arcgis.com/zAmy2uQQIuJsmD8h/arcgis/rest/services/Air_pollution_and_cancer/FeatureServer
- Layer: `NO2 concentration (μm/m³) (monthly average 07/2019)` (`esriGeometryPoint`)
- Owner: `A.Zaforemska2_ncluni`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
