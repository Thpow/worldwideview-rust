# AFDC Collocated Public EV Stations — Alternative Fuel Corridor Stations

WorldWideView Rust data-source package for `arcgis.4a3fd6a18611.l1`.

ArcGIS FeatureServer layer 'Alternative Fuel Corridor Stations' from 'AFDC Collocated Public EV Stations'. This layer displays publicly accessible electric vehicle charging stations that are collocated within 250ft of a gasoline service station or related business service across the state of Washington. Data is sourced from the U.S. Department of Energy's National Renewable Energy Lab (NREL).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4a3fd6a18611489d9aa781d17cb6d8f6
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
