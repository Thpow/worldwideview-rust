# Climate scenarios climate risk

WorldWideView Rust data-source package for `arcgis.ad11c2ec4ae8.l0`.

ArcGIS FeatureServer layer 'climate_scenarios_climate_risk' from 'Climate scenarios climate risk'. The climate risk layer shows the climate risks to port, expressed as either the annual expected physical asset damages (million USD per year) or the downtime (number of days per year). A user can select the metric they are interested in and the time period, and click on the port to get the total risk across hazards, and the contribution of differen

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ad11c2ec4ae8400dbd3d8ba0c4ad56c3
- Service: https://services9.arcgis.com/weJ1QsnbMYJlCHdG/arcgis/rest/services/climate_scenarios_climate_risk/FeatureServer
- Layer: `climate_scenarios_climate_risk` (`esriGeometryPoint`)
- Owner: `IMF-portwatch_imf_dataviz`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
