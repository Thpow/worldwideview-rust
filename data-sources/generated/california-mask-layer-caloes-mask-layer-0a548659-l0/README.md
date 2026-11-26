# California Mask Layer — CalOES Mask Layer

WorldWideView Rust data-source package for `arcgis.0a548659dcb1.l0`.

ArcGIS FeatureServer layer 'CalOES_Mask_Layer' from 'California Mask Layer'. This layer provides a California mask for Cal OES GIS applications, supporting statewide map display control and operational workflows.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0a548659dcb14489be58ea928ac24c83
- Service: https://services.arcgis.com/BLN4oKB0N1YSgvY8/arcgis/rest/services/CalOES_Mask_Layer_(View_Only)/FeatureServer
- Layer: `CalOES_Mask_Layer` (`esriGeometryPolygon`)
- Owner: `CA_Office_of_Emergency_Services_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
