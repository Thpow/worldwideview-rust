# Cityworks — Address Point

WorldWideView Rust data-source package for `arcgis.4e7ef296918b.l0`.

ArcGIS FeatureServer layer 'AddressPoint' from 'Cityworks'. Cityworks' new feature service. All layers will eventually be included here. Currently replacing Public Works, Solid Waste, Transportation, Garage, and Administrative feature services. MXD at G:/Services/Cityworks.mxd Data at G:/Data.gdb

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4e7ef296918b4d019d3e17bf361fb4f3
- Service: https://services7.arcgis.com/HZJeRdkWfUYMPJ0A/arcgis/rest/services/Cityworks/FeatureServer
- Layer: `AddressPoint` (`esriGeometryPoint`)
- Owner: `GIS_Admin_TI`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
