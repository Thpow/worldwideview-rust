# County Data — Highway Labels

WorldWideView Rust data-source package for `arcgis.24ed2c16aef3.l0`.

ArcGIS FeatureServer layer 'Highway Labels' from 'County Data'. Supporting El Dorado County Data for the Vegetation Mgmt/Dspace program.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=24ed2c16aef34d14b6420de4542fc658
- Service: https://services.arcgis.com/UHg8l1wC48WQyDSO/arcgis/rest/services/County_Data/FeatureServer
- Layer: `Highway Labels` (`esriGeometryPolyline`)
- Owner: `edcgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
