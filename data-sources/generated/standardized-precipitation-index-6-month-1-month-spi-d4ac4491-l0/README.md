# Standardized Precipitation Index 6-month — 1-month SPI

WorldWideView Rust data-source package for `arcgis.d4ac4491a8c8.l0`.

ArcGIS FeatureServer layer '1-month SPI' from 'Standardized Precipitation Index 6-month'. Standardized Precipitation Index (SPI) calculated from CHIRPS. Current month: August 2022.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d4ac4491a8c84457a34385f6419ac328
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/SPI_recent/FeatureServer
- Layer: `1-month SPI` (`esriGeometryPolygon`)
- Owner: `esri_observations`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
