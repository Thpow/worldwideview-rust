# Hydrant Network — WATER Hydrant CITY

WorldWideView Rust data-source package for `arcgis.f58988ae5985.l0`.

ArcGIS FeatureServer layer 'WATER_HYDRANT_CITY' from 'Hydrant Network'. The purpose of this dataset is to display hydrant location in relation to water pipe, to show hydrant-water network connectivity. This is not a true hydrant location.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f58988ae59854804b441fde37b4b9486
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/Hydrant_Network/FeatureServer
- Layer: `WATER_HYDRANT_CITY` (`esriGeometryPoint`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
