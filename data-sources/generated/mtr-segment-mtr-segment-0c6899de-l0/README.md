# MTR Segment

WorldWideView Rust data-source package for `arcgis.0c6899de28af.l0`.

ArcGIS FeatureServer layer 'MTR_Segment' from 'MTR_Segment'. Military Training Routes (MTRs) seen on the United States, Puerto Rico, and Virgin Islands' Enroute charts

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0c6899de28af447c801231ed7ba7baa6
- Service: https://services6.arcgis.com/ssFJjBXIUyZDrSYZ/arcgis/rest/services/MTRSegment/FeatureServer
- Layer: `MTR_Segment` (`esriGeometryPolyline`)
- Owner: `AeronauticalInformationServices_FAA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
