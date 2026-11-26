# Pending Special Use Airspace

WorldWideView Rust data-source package for `arcgis.ac09bd0cf416.l0`.

ArcGIS FeatureServer layer 'Pending_Special_Use_Airspace' from 'Pending_Special_Use_Airspace'. Special Use Airspace depicted on the United States, Puerto Rico, and Virgin Islands’ aeronautical charts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ac09bd0cf4164870bc7b68e60e8e09fb
- Service: https://services6.arcgis.com/ssFJjBXIUyZDrSYZ/arcgis/rest/services/Pending_Special_Use_Airspace/FeatureServer
- Layer: `Pending_Special_Use_Airspace` (`esriGeometryPolygon`)
- Owner: `AeronauticalInformationServices_FAA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
