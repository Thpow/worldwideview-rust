# KYTC - NDFD SnowFall — Amount by Time

WorldWideView Rust data-source package for `arcgis.de7c585211d0.l0`.

ArcGIS FeatureServer layer 'Amount by Time' from 'KYTC - NDFD SnowFall'. This feature service provides access to spatial datasets that show forecasted snowfall data from the National Weather Service (NWS).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=de7c585211d04e9b92be941c2397b1d0
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NDFD_SnowFall_v1/FeatureServer
- Layer: `Amount by Time` (`esriGeometryPolygon`)
- Owner: `KYTCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
