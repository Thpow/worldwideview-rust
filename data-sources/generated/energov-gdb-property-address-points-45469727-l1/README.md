# Energov_gdb: Property_Address_Points

WorldWideView Rust data-source package for `arcgis.45469727fedd.l1`.

ArcGIS FeatureServer layer 'Property_Address_Points' from 'Energov_gdb'. Authoritative Database for Energov Integration with GIS. Last Database Overwrite was completed on 10/04/2023 by B&W in order to fix an editing error message.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=45469727fedd4e9a82d2bc899bd7119d
- Service: https://services5.arcgis.com/XWUAZV69Zk3cPZHa/arcgis/rest/services/Energov_gdb/FeatureServer
- Layer: `Property_Address_Points` (`esriGeometryPoint`)
- Owner: `westmontgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
