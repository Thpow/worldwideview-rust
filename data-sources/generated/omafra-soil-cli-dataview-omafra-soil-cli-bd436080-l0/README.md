# Omafra Soil CLI DataView — Omafra Soil CLI

WorldWideView Rust data-source package for `arcgis.bd4360808b3f.l0`.

ArcGIS FeatureServer layer 'OMAFRA_Soil_CLI' from 'OMAFRA_Soil_CLI_DataView'. Soil Inventory within SDG. Ontario Ministry of Agriculture, Food, and Rural Affairs and Agriculture and Agri-Food Canada, in cooperation with the MNR, have compiled a geo-soil data mapped on a county basis into a digitally stitched and standardized.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bd4360808b3f439ab18a986c120ab4d0
- Service: https://services5.arcgis.com/zEv9BLFdYq38maPG/arcgis/rest/services/OMAFRA_Soil_CLI_DataView/FeatureServer
- Layer: `OMAFRA_Soil_CLI` (`esriGeometryPolygon`)
- Owner: `Sade`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
