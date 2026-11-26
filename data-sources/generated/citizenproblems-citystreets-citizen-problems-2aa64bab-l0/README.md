# Citizen Problems CityStreets — Citizen Problems

WorldWideView Rust data-source package for `arcgis.2aa64bab7fb1.l0`.

ArcGIS FeatureServer layer 'Citizen Problems' from 'CitizenProblems_CityStreets'. A public view of street problems reported by the public through focused citizen engagement apps.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2aa64bab7fb14707aaf37684c1467e79
- Service: https://services.arcgis.com/VuwCBhloG26S6mpc/arcgis/rest/services/CitizenProblems_CityStreets/FeatureServer
- Layer: `Citizen Problems` (`esriGeometryPoint`)
- Owner: `gisagoladmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
