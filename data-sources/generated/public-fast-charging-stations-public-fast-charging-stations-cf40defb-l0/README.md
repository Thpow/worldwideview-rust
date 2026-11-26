# Public Fast Charging Stations

WorldWideView Rust data-source package for `arcgis.cf40defb1c84.l0`.

ArcGIS FeatureServer layer 'Public Fast Charging Stations' from 'Public Fast Charging Stations'. Existing Direct Current Fast Charging (DCFC) in Minnesota

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cf40defb1c8448fbba79fb8ab7783a40
- Service: https://services.arcgis.com/qWbGMYB49y8mLbRt/arcgis/rest/services/Existing_DCFC_Stations_AFDC_View/FeatureServer
- Layer: `Public Fast Charging Stations` (`esriGeometryPoint`)
- Owner: `MnDOT_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
