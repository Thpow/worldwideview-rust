# AFDC Feature Layers — Alternative Fuel Corridor Stations

WorldWideView Rust data-source package for `arcgis.4623d3c073d7.l1`.

ArcGIS FeatureServer layer 'Alternative Fuel Corridor Stations' from 'AFDC Feature Layers'. This Feature Service hosts layers containing AFDC EV Charging Station datasets for Washington State.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4623d3c073d74d3f9c51ed4323b39c60
- Service: https://services.arcgis.com/IYrj3otxNjPsrTRD/arcgis/rest/services/AFDC_Feature_Layers/FeatureServer
- Layer: `Alternative Fuel Corridor Stations` (`esriGeometryPoint`)
- Owner: `Timmons_wsdot`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
