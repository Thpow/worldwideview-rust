# WS NRMP Daily Status View — Grid Lines

WorldWideView Rust data-source package for `arcgis.4ea1ec221ecc.l0`.

ArcGIS FeatureServer layer 'Grid_Lines' from 'WS NRMP Daily Status View Feature Layer'. USDA APHIS Wildlife Services (WS) National Rabies Management Program (NRMP) Oral Rabies Vaccine (ORV) activities status documenting current ORV efforts in the Eastern United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4ea1ec221ecc41728f8c64b840283470
- Service: https://services7.arcgis.com/2C1NQ7u6M6SXoa8p/arcgis/rest/services/WS_NRMP_Daily_Status_Shared2/FeatureServer
- Layer: `Grid_Lines` (`esriGeometryPolyline`)
- Owner: `28200406300030077298_usda_mrp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
