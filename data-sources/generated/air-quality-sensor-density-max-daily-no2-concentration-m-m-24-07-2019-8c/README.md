# Air quality sensor density

WorldWideView Rust data-source package for `arcgis.8c85663eca27.l1`.

ArcGIS FeatureServer layer 'Max daily NO2 concentration (μm/m³) (24/07/2019)' from 'Air quality sensor density'. Density of Urban Observatory sensors measuring NO2 in Newcastle

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8c85663eca274e5d85187413df514d80
- Service: https://services3.arcgis.com/zAmy2uQQIuJsmD8h/arcgis/rest/services/Air_quality_sensor_density/FeatureServer
- Layer: `Max daily NO2 concentration (μm/m³) (24/07/2019)` (`esriGeometryPoint`)
- Owner: `A.Zaforemska2_ncluni`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
